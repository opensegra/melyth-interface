use std::borrow::Cow;
use std::collections::HashMap;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::components::widget_mark::WidgetMark;
use crate::hit_path::hit_list::HitTarget;
use crate::layout::leaf_paint_context::LeafPaintContext;
use crate::layout::region_frame::RegionType;
use crate::tree::blast_radius::BlastRadius;
use crate::tree::drawn_item_bounds::drawn_bounds;
use crate::tree::interface_node::InterfaceNodeKind;
use crate::tree::interface_tree::InterfaceTree;
use crate::tree::interface_tree_error::InterfaceTreeError;
use crate::tree::node_id::{InterfaceNodeId, NO_NODE_INDEX, TreePartId};
use crate::tree::node_rect::TreeNodeRect;
use crate::tree::region_reads::RegionReads;
use crate::tree::region_tree::RegionPiece;
use crate::tree::section_cuts::DrawnSection;
use crate::tree::shown_reads::ShownReads;
use crate::tree::widget_reads::WidgetReads;

const UNBUILT_NODE: InterfaceNodeId = InterfaceNodeId { index: NO_NODE_INDEX, generation: 0 };

#[derive(Clone, Copy)]
pub struct SectionsLaidOut<'laid> {
    pub draws: &'laid [DrawItem],
    pub targets: &'laid [HitTarget],
    pub sections: &'laid [DrawnSection],
}

type ReadsOf<'reads> = dyn Fn(RegionType, &HitTarget) -> Cow<'reads, [FieldKey]> + 'reads;

#[derive(Clone, Debug, PartialEq)]
struct HeldRun {
    node: InterfaceNodeId,
    control_id: Option<String>,
    reads: Vec<FieldKey>,
    hit: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct SectionInput {
    draws_start: usize,
    reads: Vec<Vec<FieldKey>>,
    shown: ShownReads,
}

impl SectionInput {
    fn matches(&self, draws_start: usize, reads: &[Cow<'_, [FieldKey]>], shown: &ShownReads) -> bool {
        self.draws_start == draws_start
            && self.reads.len() == reads.len()
            && self.reads.iter().zip(reads).all(|(kept, read)| kept.as_slice() == &**read)
            && self.shown == *shown
    }

    fn of(draws_start: usize, reads: &[Cow<'_, [FieldKey]>], shown: &ShownReads) -> Self {
        Self { draws_start, reads: reads.iter().map(|read| read.to_vec()).collect(), shown: shown.clone() }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct HeldSection {
    region: RegionType,
    node: InterfaceNodeId,
    runs: Vec<HeldRun>,
    input: SectionInput,
}

const Y_BUCKETS: usize = 32;

struct ShapedRun {
    owner: Option<usize>,
    draws: std::ops::Range<usize>,
    hit: Option<usize>,
    rect: Option<PointRect>,
}

impl ShapedRun {
    fn mark_count(&self) -> usize {
        self.draws.len() + usize::from(self.hit.is_some())
    }
}

struct TargetLookup {
    min_y: f32,
    max_y: f32,
    inv_span: f32,
    starts: [u32; Y_BUCKETS + 1],
    members: Vec<u32>,
}

impl TargetLookup {
    fn of(targets: &[&HitTarget]) -> Option<Self> {
        if targets.len() <= 8 {
            return None;
        }

        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;

        for target in targets {
            min_y = min_y.min(target.rect.y);
            max_y = max_y.max(target.rect.max_y());
        }

        let inv_span = if max_y > min_y { Y_BUCKETS as f32 / (max_y - min_y) } else { 0.0 };
        let spans: Vec<(usize, usize)> = targets
            .iter()
            .map(|target| (bucket_of(target.rect.y, min_y, inv_span), bucket_of(target.rect.max_y(), min_y, inv_span)))
            .collect();
        let mut starts = [0_u32; Y_BUCKETS + 1];

        for (first, last) in &spans {
            for bucket in *first..=*last {
                starts[bucket + 1] += 1;
            }
        }

        for bucket in 0..Y_BUCKETS {
            starts[bucket + 1] += starts[bucket];
        }

        let mut filled = starts;
        let mut members = vec![0_u32; starts[Y_BUCKETS] as usize];

        for (index, (first, last)) in spans.iter().enumerate() {
            for bucket in *first..=*last {
                members[filled[bucket] as usize] = index as u32;
                filled[bucket] += 1;
            }
        }

        Some(Self { min_y, max_y, inv_span, starts, members })
    }

    fn owner_of(&self, anchor: RegionPoint, targets: &[&HitTarget]) -> Option<usize> {
        if anchor.y < self.min_y || anchor.y > self.max_y {
            return None;
        }

        let bucket = bucket_of(anchor.y, self.min_y, self.inv_span);
        let members = &self.members[self.starts[bucket] as usize..self.starts[bucket + 1] as usize];

        members.iter().rev().copied().map(|index| index as usize).find(|&index| targets[index].rect.contains(anchor))
    }
}

fn bucket_of(y: f32, min_y: f32, inv_span: f32) -> usize {
    ((y - min_y) * inv_span).clamp(0.0, (Y_BUCKETS - 1) as f32) as usize
}

#[derive(Clone)]
pub struct SectionedPartTree {
    tree: InterfaceTree<RegionPiece>,
    part: TreePartId,
    area: InterfaceNodeId,
    regions: Vec<(RegionType, InterfaceNodeId)>,
    canvas: Option<InterfaceNodeId>,
    held: Vec<HeldSection>,
    widget_reads: HashMap<InterfaceNodeId, WidgetReads>,
    section_builds: u64,
}

impl SectionedPartTree {
    pub fn new(part: TreePartId) -> SectionedPartTree {
        let mut tree = InterfaceTree::with_capacity(256);
        let area = skeleton_of(&mut tree, part).unwrap_or(UNBUILT_NODE);

        SectionedPartTree {
            tree,
            part,
            area,
            regions: Vec::new(),
            canvas: None,
            held: Vec::new(),
            widget_reads: HashMap::new(),
            section_builds: 0,
        }
    }

    pub fn tree(&self) -> &InterfaceTree<RegionPiece> {
        &self.tree
    }

    pub fn area(&self) -> InterfaceNodeId {
        self.area
    }

    pub fn canvas(&self) -> Option<InterfaceNodeId> {
        self.canvas
    }

    pub fn section_builds(&self) -> u64 {
        self.section_builds
    }

    pub fn region_node(&self, region: RegionType) -> Option<InterfaceNodeId> {
        self.regions.iter().find(|(held, _)| *held == region).map(|(_, node)| *node)
    }

    pub fn drawn_sections(&self) -> impl Iterator<Item = (RegionType, InterfaceNodeId)> + '_ {
        self.held.iter().map(|section| (section.region, section.node))
    }

    pub fn widget_reads(&self) -> impl Iterator<Item = &WidgetReads> + '_ {
        self.widget_reads.values()
    }

    pub fn held_widget_reads(&self) -> impl Iterator<Item = (InterfaceNodeId, &[FieldKey])> + '_ {
        self.held.iter().flat_map(|section| section.runs.iter().map(|run| (run.node, run.reads.as_slice())))
    }

    pub fn widgets_reading(&self, changed: FieldKey) -> Vec<InterfaceNodeId> {
        let Some(readers) = self.tree.readers_of_key.get(&changed.key) else { return Vec::new() };

        readers
            .iter()
            .filter(|reader| self.tree.node(reader.node).is_ok())
            .filter(|reader| self.tree.read_member(**reader).overlaps(changed.member))
            .map(|reader| reader.node)
            .collect()
    }

    pub fn show_canvas(&mut self, shown: bool) -> BlastRadius {
        match (shown, self.canvas) {
            (true, None) => {
                self.canvas = self.tree.add_container(self.area, InterfaceNodeKind::ViewportLayer, self.part).ok();

                BlastRadius::default()
            }
            (false, Some(held)) => {
                self.canvas = None;

                self.tree.remove_subtree(held).unwrap_or_default()
            }
            _ => BlastRadius::default(),
        }
    }

    pub fn adopt_sections<'reads>(&mut self, laid: SectionsLaidOut<'_>, reads_of: &ReadsOf<'reads>) -> BlastRadius {
        self.adopt_shown_sections(laid, reads_of, &ShownReads::default())
    }

    pub fn adopt_shown_sections<'reads>(
        &mut self,
        laid: SectionsLaidOut<'_>,
        reads_of: &ReadsOf<'reads>,
        shown: &ShownReads,
    ) -> BlastRadius {
        let mut radius = BlastRadius::default();
        let mut held: Vec<Option<HeldSection>> = std::mem::take(&mut self.held).into_iter().map(Some).collect();
        let mut placed = Vec::with_capacity(laid.sections.len());

        for (position, section) in laid.sections.iter().enumerate() {
            let targets: Vec<&HitTarget> =
                section.hits.iter().flat_map(|range| laid.targets.get(range.clone()).unwrap_or_default()).collect();
            let draws = laid.draws.get(section.draws.clone()).unwrap_or_default();
            let reads: Vec<Cow<'_, [FieldKey]>> =
                targets.iter().map(|target| reads_of(section.region, target)).collect();
            let previous = held.get_mut(position).and_then(Option::take);

            if let Some(section_held) = previous.as_ref()
                && section_held.region == section.region
                && section_held.input.matches(section.draws.start, &reads, shown)
                && instances_match(&self.tree, &section_held.runs, draws, &targets)
            {
                placed.extend(previous);
                continue;
            }

            let runs = runs_of(draws, &targets, (shown, section.draws.start));
            let shaped: Vec<HeldRun> =
                runs.iter().map(|run| shape_of(run, &targets, &reads, (shown, section.draws.start))).collect();
            let input = SectionInput::of(section.draws.start, &reads, shown);

            match previous {
                Some(mut section_held)
                    if section_held.region == section.region && same_shape(&section_held.runs, &shaped) =>
                {
                    radius.add(self.reseat_runs(&section_held, &runs, draws, &targets));
                    section_held.input = input;
                    placed.push(section_held);
                }
                replaced => {
                    if let Some(replaced) = replaced {
                        radius.add(self.tree.remove_subtree(replaced.node).unwrap_or_default());
                    }

                    if let Ok((mut section_held, added)) =
                        self.add_section(section.region, &runs, shaped, draws, &targets)
                    {
                        radius.add(added);
                        section_held.input = input;
                        placed.push(section_held);
                        self.section_builds += 1;
                    }
                }
            }
        }

        for leftover in held.into_iter().flatten() {
            radius.add(self.tree.remove_subtree(leftover.node).unwrap_or_default());
        }

        self.held = placed;
        self.tree.regions_to_lay_out.clear();
        self.forget_freed_widgets();

        radius
    }

    pub fn adopt_for_changes<'reads>(
        &mut self,
        changed: &[FieldKey],
        laid: SectionsLaidOut<'_>,
        reads_of: &ReadsOf<'reads>,
        context: &mut LeafPaintContext<'_>,
    ) -> Option<BlastRadius> {
        if changed.is_empty() || laid.sections.len() != self.held.len() {
            return None;
        }

        let mut fresh: HashMap<InterfaceNodeId, (TreeNodeRect, Vec<WidgetMark>)> = HashMap::new();
        let mut inputs: Vec<Option<SectionInput>> = Vec::with_capacity(self.held.len());

        for (section, held) in laid.sections.iter().zip(&self.held) {
            let targets: Vec<&HitTarget> =
                section.hits.iter().flat_map(|range| laid.targets.get(range.clone()).unwrap_or_default()).collect();
            let draws = laid.draws.get(section.draws.clone()).unwrap_or_default();
            let reads: Vec<Cow<'_, [FieldKey]>> =
                targets.iter().map(|target| reads_of(section.region, target)).collect();

            if held.region == section.region
                && held.input.matches(section.draws.start, &reads, &ShownReads::default())
                && instances_match(&self.tree, &held.runs, draws, &targets)
            {
                inputs.push(None);
                continue;
            }

            let runs = runs_of(draws, &targets, (&ShownReads::default(), 0));
            let shaped: Vec<HeldRun> =
                runs.iter().map(|run| shape_of(run, &targets, &reads, (&ShownReads::default(), 0))).collect();

            if held.region != section.region || !same_shape(&held.runs, &shaped) {
                return None;
            }

            for (kept, run) in held.runs.iter().zip(&runs) {
                if marks_match(self.tree.instances_of(kept.node.index), run, draws, &targets) {
                    continue;
                }

                fresh.insert(kept.node, (node_rect_of(run.rect), materialize_marks(run, draws, &targets)));
            }

            inputs.push(Some(SectionInput::of(section.draws.start, &reads, &ShownReads::default())));
        }

        let reached: std::collections::HashSet<InterfaceNodeId> =
            changed.iter().flat_map(|key| self.widgets_reading(*key)).collect();

        if fresh.keys().any(|node| !reached.contains(node)) {
            return None;
        }

        for (node, (rect, _)) in &fresh {
            self.tree.nodes[node.index as usize].rect = *rect;
        }

        for (held, input) in self.held.iter_mut().zip(inputs) {
            if let Some(input) = input {
                held.input = input;
            }
        }

        let radius = self.tree.apply_change_set(
            changed,
            |_, node, content| {
                if let Some((_, marks)) = fresh.get(&node) {
                    *content = RegionPiece::Decoration { marks: marks.clone() };
                }
            },
            context,
        );

        self.tree.regions_to_lay_out.clear();

        Some(radius)
    }

    fn reseat_runs(
        &mut self,
        section: &HeldSection,
        runs: &[ShapedRun],
        draws: &[DrawItem],
        targets: &[&HitTarget],
    ) -> BlastRadius {
        let mut radius = BlastRadius::default();

        for (held, run) in section.runs.iter().zip(runs) {
            if marks_match(self.tree.instances_of(held.node.index), run, draws, targets) {
                continue;
            }

            radius.add(seat_run(&mut self.tree, held.node, run, draws, targets));
        }

        radius
    }

    fn add_section(
        &mut self,
        region: RegionType,
        runs: &[ShapedRun],
        shaped: Vec<HeldRun>,
        draws: &[DrawItem],
        targets: &[&HitTarget],
    ) -> Result<(HeldSection, BlastRadius), InterfaceTreeError> {
        let region_node = self.region_node_or_added(region)?;
        let node = self.tree.add_container(region_node, InterfaceNodeKind::Layout, self.part)?;
        let mut radius = BlastRadius::default();
        let mut held_runs = Vec::with_capacity(shaped.len());

        for (run, mut held) in runs.iter().zip(shaped) {
            let piece = RegionPiece::Decoration { marks: Vec::new() };
            let widget = self.tree.add_widget(node, self.part, piece, &held.reads)?;

            radius.add(seat_run(&mut self.tree, widget, run, draws, targets));

            if let Some(control_id) = &held.control_id {
                self.widget_reads.insert(widget, widget_reads_of(control_id, &held.reads));
            }

            held.node = widget;
            held_runs.push(held);
        }

        Ok((HeldSection { region, node, runs: held_runs, input: SectionInput::default() }, radius))
    }

    fn region_node_or_added(&mut self, region: RegionType) -> Result<InterfaceNodeId, InterfaceTreeError> {
        if let Some(node) = self.region_node(region) {
            return Ok(node);
        }

        let node = self.tree.add_container(self.area, InterfaceNodeKind::Region, self.part)?;

        self.regions.push((region, node));

        Ok(node)
    }

    fn forget_freed_widgets(&mut self) {
        let tree = &self.tree;

        self.widget_reads.retain(|widget, _| tree.node(*widget).is_ok());
    }
}

fn skeleton_of(tree: &mut InterfaceTree<RegionPiece>, part: TreePartId) -> Result<InterfaceNodeId, InterfaceTreeError> {
    let window = tree.add_window(part);
    let workspace = tree.add_container(window, InterfaceNodeKind::Workspace, part)?;

    tree.add_container(workspace, InterfaceNodeKind::Area, part)
}

fn runs_of(draws: &[DrawItem], targets: &[&HitTarget], (shown, first_draw): (&ShownReads, usize)) -> Vec<ShapedRun> {
    let mut runs: Vec<ShapedRun> = Vec::new();
    let lookup = TargetLookup::of(targets);
    let mut previous_shown = None;

    for (index, drawn) in draws.iter().enumerate() {
        let current = runs.last().and_then(|run| run.owner);
        let bounds = drawn_bounds(drawn);
        let owner = bounds.map_or(current, |rect| owner_of(rect, targets, lookup.as_ref(), current));
        let shown_run = shown.run_holding(first_draw + index);
        let passive_crosses_shown = owner.is_none() && shown_run != previous_shown;

        previous_shown = shown_run;

        if runs.last().is_none_or(|run| run.owner != owner || passive_crosses_shown) {
            runs.push(ShapedRun { owner, draws: index..index, hit: None, rect: None });
        }

        if let Some(run) = runs.last_mut() {
            run.rect = joined(run.rect, bounds);
            run.draws.end = index + 1;
        }
    }

    let mut first_run_of: Vec<Option<usize>> = vec![None; targets.len()];

    for (position, run) in runs.iter().enumerate() {
        if let Some(owner) = run.owner
            && first_run_of[owner].is_none()
        {
            first_run_of[owner] = Some(position);
        }
    }

    for (owner, target) in targets.iter().enumerate() {
        match first_run_of[owner] {
            Some(position) => {
                let run = &mut runs[position];

                run.rect = joined(run.rect, Some(target.rect));
                run.hit = Some(owner);
            }
            None => runs.push(ShapedRun { owner: Some(owner), draws: 0..0, hit: Some(owner), rect: Some(target.rect) }),
        }
    }

    runs
}

fn owner_of(
    bounds: PointRect,
    targets: &[&HitTarget],
    lookup: Option<&TargetLookup>,
    current: Option<usize>,
) -> Option<usize> {
    let anchor = RegionPoint { x: bounds.x + bounds.width * 0.5, y: bounds.y + bounds.height * 0.5 };

    if let Some(held) = current
        && targets[held].rect.contains(anchor)
    {
        return Some(held);
    }

    match lookup {
        Some(indexed) => indexed.owner_of(anchor, targets),
        None => targets.iter().rposition(|target| target.rect.contains(anchor)),
    }
}

fn marks_match(instances: &[WidgetMark], run: &ShapedRun, draws: &[DrawItem], targets: &[&HitTarget]) -> bool {
    if instances.len() != run.mark_count() {
        return false;
    }

    let (drawn, hit) = instances.split_at(run.draws.len());
    let draws_match = drawn.iter().zip(&draws[run.draws.clone()]).all(|(mark, held)| match mark {
        WidgetMark::Draw(kept) => kept == held,
        _ => false,
    });
    let hit_matches = match (hit.first(), run.hit) {
        (Some(WidgetMark::Hit(kept)), Some(owner)) => **kept == *targets[owner],
        (None, None) => true,
        _ => false,
    };

    draws_match && hit_matches
}

fn materialize_marks(run: &ShapedRun, draws: &[DrawItem], targets: &[&HitTarget]) -> Vec<WidgetMark> {
    let mut marks = Vec::with_capacity(run.mark_count());

    marks.extend(draws[run.draws.clone()].iter().cloned().map(WidgetMark::Draw));
    marks.extend(run.hit.map(|owner| WidgetMark::Hit(Box::new((*targets[owner]).clone()))));

    marks
}

fn instances_match(
    tree: &InterfaceTree<RegionPiece>,
    runs: &[HeldRun],
    draws: &[DrawItem],
    targets: &[&HitTarget],
) -> bool {
    let mut drawn = draws.iter();
    let mut hits = 0;

    for run in runs {
        let instances = tree.instances_of(run.node.index);
        let (marks, hit) = match run.hit {
            Some(owner) => match instances.split_last() {
                Some((last, marks)) => (marks, Some((last, owner))),
                None => return false,
            },
            None => (instances, None),
        };
        let draws_match = marks.iter().all(|mark| match (mark, drawn.next()) {
            (WidgetMark::Draw(kept), Some(shown)) => kept == shown,
            _ => false,
        });
        let hit_matches = hit.is_none_or(|(mark, owner)| match (mark, targets.get(owner)) {
            (WidgetMark::Hit(kept), Some(target)) => **kept == **target,
            _ => false,
        });

        if !draws_match || !hit_matches {
            return false;
        }

        hits += usize::from(hit.is_some());
    }

    drawn.next().is_none() && hits == targets.len()
}

fn seat_run(
    tree: &mut InterfaceTree<RegionPiece>,
    widget: InterfaceNodeId,
    run: &ShapedRun,
    draws: &[DrawItem],
    targets: &[&HitTarget],
) -> BlastRadius {
    tree.seat_painted_with(widget, node_rect_of(run.rect), run.mark_count(), |slots| {
        let (drawn, hit) = slots.split_at_mut(run.draws.len());

        for (slot, shown) in drawn.iter_mut().zip(&draws[run.draws.clone()]) {
            *slot = WidgetMark::Draw(shown.clone());
        }

        if let (Some(slot), Some(owner)) = (hit.first_mut(), run.hit) {
            *slot = WidgetMark::Hit(Box::new((*targets[owner]).clone()));
        }
    })
}

fn joined(held: Option<PointRect>, added: Option<PointRect>) -> Option<PointRect> {
    match (held, added) {
        (Some(rect), Some(more)) => Some(rect.union(more)),
        (rect, None) | (None, rect) => rect,
    }
}

fn shape_of(
    run: &ShapedRun,
    targets: &[&HitTarget],
    reads: &[Cow<'_, [FieldKey]>],
    (shown, first_draw): (&ShownReads, usize),
) -> HeldRun {
    let control_id = run.owner.map(|owner| targets[owner].control_id.clone());
    let drawn = run.draws.clone().map(|index| first_draw + index);
    let shown_reads = shown.reads_over(drawn);
    let reads = match shown_reads.is_empty() {
        true => run.owner.map(|owner| reads[owner].to_vec()).unwrap_or_default(),
        false => shown_reads,
    };

    HeldRun { node: UNBUILT_NODE, control_id, reads, hit: run.hit }
}

fn same_shape(held: &[HeldRun], shaped: &[HeldRun]) -> bool {
    held.len() == shaped.len()
        && held.iter().zip(shaped).all(|(kept, new)| kept.control_id == new.control_id && kept.reads == new.reads)
}

fn widget_reads_of(control_id: &str, reads: &[FieldKey]) -> WidgetReads {
    let mut keys: Vec<DataKey> = reads.iter().map(|read| read.key).collect();

    keys.sort_unstable();
    keys.dedup();

    WidgetReads { control_id: control_id.to_owned(), reads: keys }
}

fn node_rect_of(rect: Option<PointRect>) -> TreeNodeRect {
    rect.map_or_else(TreeNodeRect::default, |shown| TreeNodeRect {
        x: shown.x,
        y: shown.y,
        width: shown.width,
        height: shown.height,
    })
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectionReads {
    by_control: HashMap<String, Vec<FieldKey>>,
    by_region: RegionReads,
}

impl SectionReads {
    pub fn of<'reads>(
        widgets: impl Iterator<Item = &'reads WidgetReads>,
        region_reads: &dyn Fn(RegionType) -> Vec<DataKey>,
    ) -> SectionReads {
        SectionReads::with_regions(widgets, RegionReads::of(region_reads))
    }

    pub fn with_regions<'reads>(
        widgets: impl Iterator<Item = &'reads WidgetReads>,
        by_region: RegionReads,
    ) -> SectionReads {
        let mut by_control: HashMap<String, Vec<FieldKey>> = HashMap::new();

        for widget in widgets {
            let held = by_control.entry(widget.control_id.clone()).or_default();

            held.extend(widget.reads.iter().copied().map(FieldKey::whole));
        }

        for held in by_control.values_mut() {
            held.sort_unstable();
            held.dedup();
        }

        SectionReads { by_control, by_region }
    }

    pub fn reads_of(&self, region: RegionType, target: &HitTarget) -> Cow<'_, [FieldKey]> {
        match self.by_control.get(&target.control_id) {
            Some(reads) if !reads.is_empty() => Cow::Borrowed(reads),
            _ => Cow::Borrowed(self.by_region.reads_of(region)),
        }
    }
}
