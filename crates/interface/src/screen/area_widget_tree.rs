use std::collections::HashMap;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::components::widget_mark::WidgetMark;
use crate::layout::region_frame::{PlacedRegion, RegionType};
use crate::screen::area_widget_graft::grafted_widgets;
use crate::screen::area_widget_parts::{
    AreaWidgetInputs, ContainerStep, ShownRegion, SortedWidget, WidgetPlace, decoration_id_of, sorted_reads,
};
use crate::screen::paint_group::{PaintGroup, PaintGroupId, area_widget_group_id};
use crate::screen::window_tree::WindowTree;
use crate::tree::drawn_item_bounds::{anchor_of, drawn_bounds};
use crate::tree::interface_node::InterfaceNodeKind;
use crate::tree::interface_tree_error::InterfaceTreeError;
use crate::tree::node_id::{InterfaceNodeId, TreePartId};
use crate::tree::node_rect::TreeNodeRect;
use crate::tree::read_keys::reads_reaching;
use crate::tree::region_tree::RegionPiece;

#[derive(Clone, Debug, PartialEq)]
pub struct AreaWidget {
    pub place: WidgetPlace,
    pub reads: Vec<DataKey>,
    pub bounds: PointRect,
    field_reads: Vec<FieldKey>,
    path: Vec<ContainerStep>,
    node: InterfaceNodeId,
}

impl AreaWidget {
    pub fn node(&self) -> InterfaceNodeId {
        self.node
    }

    pub fn containers(&self) -> &[ContainerStep] {
        &self.path
    }
}

#[derive(Default)]
pub struct AreaWidgetTree {
    area_node: Option<InterfaceNodeId>,
    widgets: Vec<AreaWidget>,
    regions: Vec<(RegionType, InterfaceNodeId)>,
    region_reads: Vec<DataKey>,
    widget_reads: Vec<DataKey>,
    built: bool,
    grafted: bool,
    canvas: Option<InterfaceNodeId>,
    changed: Vec<usize>,
    area_id: i64,
}

fn keeps_shape_of(sorted: &SortedWidget, kept: &AreaWidget) -> bool {
    sorted.place == kept.place
        && sorted.reads == kept.reads
        && sorted.field_reads == kept.field_reads
        && sorted.path == kept.path
}

impl AreaWidgetTree {
    pub fn is_built(&self) -> bool {
        self.built
    }

    pub fn is_grafted(&self) -> bool {
        self.grafted
    }

    pub fn widgets(&self) -> &[AreaWidget] {
        &self.widgets
    }

    pub fn regions(&self) -> impl Iterator<Item = RegionType> + '_ {
        self.regions.iter().map(|(region, _)| *region)
    }

    pub fn area_node(&self) -> Option<InterfaceNodeId> {
        self.area_node
    }

    pub fn reads_key(&self, changed: DataKey) -> bool {
        reads_reaching(changed)
            .iter()
            .any(|read| self.widget_reads.binary_search(read).is_ok() || self.region_reads.binary_search(read).is_ok())
    }

    pub fn region_nodes(&self) -> &[(RegionType, InterfaceNodeId)] {
        &self.regions
    }

    pub fn canvas_node(&self) -> Option<InterfaceNodeId> {
        self.canvas
    }

    pub fn region_reads(&self) -> &[DataKey] {
        &self.region_reads
    }

    pub fn adopt(&mut self, window: &mut WindowTree, inputs: &AreaWidgetInputs<'_>) -> bool {
        let mut shown = shown_regions(inputs.placed_regions, inputs.content, inputs.region_reads);
        let grafted = inputs.part_tree.is_some();
        let canvas = inputs.part_tree.as_ref().is_some_and(|view| view.canvas.is_some());
        let sorted = match &inputs.part_tree {
            Some(view) => grafted_widgets(view, inputs, &mut shown),
            None => sorted_widgets(inputs, &shown),
        };
        let mut region_reads: Vec<DataKey> = shown.iter().flat_map(|region| region.reads.iter().copied()).collect();

        region_reads.sort_unstable();
        region_reads.dedup();

        let seated = self.area_node.is_some() && window.area_node(inputs.area_id) == self.area_node;
        let same_shape = self.built
            && seated
            && self.grafted == grafted
            && self.canvas.is_some() == canvas
            && self.area_id == inputs.area_id
            && region_reads == self.region_reads
            && shown.len() == self.regions.len()
            && shown.iter().zip(&self.regions).all(|(new, (kept, _))| new.region == *kept)
            && sorted.len() == self.widgets.len()
            && sorted.iter().zip(&self.widgets).all(|(new, kept)| keeps_shape_of(new, kept));

        self.changed.clear();

        if same_shape {
            let tree = window.tree_mut();

            for (index, widget) in sorted.into_iter().enumerate() {
                let node = self.widgets[index].node;
                let unchanged = tree.instances_of(node.index) == widget.marks.as_slice();

                if unchanged && self.widgets[index].bounds == widget.bounds {
                    continue;
                }

                tree.seat_painted(node, node_rect_of(widget.bounds), &widget.marks);
                self.widgets[index].bounds = widget.bounds;
                self.changed.push(index);
            }

            return false;
        }

        if self.rebuilt(window, inputs.area_id, (&shown, canvas), sorted).is_err() {
            window.remove_area(inputs.area_id);
            *self = AreaWidgetTree::default();

            return true;
        }

        self.region_reads = region_reads;
        self.grafted = grafted;

        true
    }

    fn rebuilt(
        &mut self,
        window: &mut WindowTree,
        area_id: i64,
        (shown, canvas): (&[ShownRegion], bool),
        sorted: Vec<SortedWidget>,
    ) -> Result<(), InterfaceTreeError> {
        let part = sorted
            .iter()
            .map(|widget| widget.part)
            .find(|part| *part != TreePartId::AREA)
            .unwrap_or(TreePartId::AREA);
        let area = window.replace_area(area_id, part)?;
        let tree = window.tree_mut();
        let mut regions = Vec::with_capacity(shown.len());

        for region in shown {
            regions.push((region.region, tree.add_container(area, InterfaceNodeKind::Region, part)?));
        }

        self.canvas =
            if canvas { Some(tree.add_container(area, InterfaceNodeKind::ViewportLayer, part)?) } else { None };

        let mut containers: HashMap<u32, InterfaceNodeId> = HashMap::new();
        let mut widgets = Vec::with_capacity(sorted.len());
        let mut widget_reads = Vec::new();

        for widget in sorted {
            let Some((_, region)) = regions.iter().find(|(shown_region, _)| *shown_region == widget.place.region)
            else {
                continue;
            };

            let mut parent = *region;

            for step in &widget.path {
                parent = match containers.get(&step.ordinal) {
                    Some(held) => *held,
                    None => {
                        let added = tree.add_container(parent, step.kind, widget.part)?;

                        containers.insert(step.ordinal, added);

                        added
                    }
                };
            }

            let node = tree.add_widget(
                parent,
                widget.part,
                RegionPiece::Decoration { marks: Vec::new() },
                &widget.field_reads,
            )?;

            tree.seat_painted(node, node_rect_of(widget.bounds), &widget.marks);
            widget_reads.extend_from_slice(&widget.reads);
            widgets.push(AreaWidget {
                place: widget.place,
                reads: widget.reads,
                bounds: widget.bounds,
                field_reads: widget.field_reads,
                path: widget.path,
                node,
            });
        }

        tree.regions_to_lay_out.clear();
        widget_reads.sort_unstable();
        widget_reads.dedup();
        self.changed = (0..widgets.len()).collect();
        self.area_node = Some(area);
        self.widgets = widgets;
        self.widget_reads = widget_reads;
        self.regions = regions;
        self.built = true;
        self.area_id = area_id;

        Ok(())
    }

    pub fn changed_groups(&self, window: &WindowTree) -> Vec<PaintGroup> {
        self.changed.iter().filter_map(|index| self.group_of(window, *index)).collect()
    }

    pub fn shown_group_ids(&self) -> impl Iterator<Item = PaintGroupId> + '_ {
        (0..self.widgets.len()).map(|index| area_widget_group_id(self.area_id, index))
    }

    pub fn every_group(&self, window: &WindowTree) -> Vec<PaintGroup> {
        (0..self.widgets.len()).filter_map(|index| self.group_of(window, index)).collect()
    }

    fn group_of(&self, window: &WindowTree, index: usize) -> Option<PaintGroup> {
        let widget = self.widgets.get(index)?;
        let tree = window.tree();

        tree.node(widget.node).ok()?;

        let items = tree
            .instances_of(widget.node.index)
            .iter()
            .filter_map(|mark| match mark {
                WidgetMark::Draw(drawn) => Some(drawn.clone()),
                WidgetMark::Empty | WidgetMark::Hit(_) => None,
            })
            .collect();

        Some(PaintGroup { id: area_widget_group_id(self.area_id, index), bounds: widget.bounds, items })
    }
}

pub(crate) fn shown_regions(
    placed: &[PlacedRegion],
    content: PointRect,
    reads_of: &dyn Fn(RegionType) -> Vec<DataKey>,
) -> Vec<ShownRegion> {
    let mut shown: Vec<ShownRegion> = placed
        .iter()
        .filter(|region| !region.hidden && !region.too_small)
        .filter_map(|region| {
            Some(ShownRegion {
                region: region.region,
                rect: region.rect?,
                reads: sorted_reads(reads_of(region.region)),
            })
        })
        .collect();

    if !shown.iter().any(|region| region.region == RegionType::Window) {
        shown.push(ShownRegion {
            region: RegionType::Window,
            rect: content,
            reads: sorted_reads(reads_of(RegionType::Window)),
        });
    }

    shown
}

fn region_at(shown: &[ShownRegion], point: RegionPoint) -> RegionType {
    shown
        .iter()
        .filter(|region| region.rect.contains(point))
        .min_by(|first, second| {
            let first_size = first.rect.width * first.rect.height;
            let second_size = second.rect.width * second.rect.height;

            first_size.total_cmp(&second_size)
        })
        .map_or(RegionType::Window, |region| region.region)
}

fn centre_of(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + rect.width * 0.5, y: rect.y + rect.height * 0.5 }
}

fn sorted_widgets(inputs: &AreaWidgetInputs<'_>, shown: &[ShownRegion]) -> Vec<SortedWidget> {
    let mut widgets: Vec<SortedWidget> = shown
        .iter()
        .map(|region| {
            let place = WidgetPlace { region: region.region, control_id: decoration_id_of(region.region) };

            SortedWidget::derived(place, Vec::new(), region.rect, None)
        })
        .collect();
    let content_count = widgets.len();
    let mut control_index: HashMap<&str, usize> = HashMap::new();

    for target in inputs.targets {
        if let Some(index) = control_index.get(target.control_id.as_str()) {
            let widget = &mut widgets[*index];

            widget.bounds = widget.bounds.union(target.rect);
            widget.hit_rect = Some(widget.hit_rect.map_or(target.rect, |rect| rect.union(target.rect)));
            continue;
        }

        let region = region_at(shown, centre_of(target.rect));
        let reads = match inputs.control_reads.get(&target.control_id) {
            Some(reads) if !reads.is_empty() => sorted_reads(reads.clone()),
            _ => shown.iter().find(|held| held.region == region).map(|held| held.reads.clone()).unwrap_or_default(),
        };

        let place = WidgetPlace { region, control_id: target.control_id.clone() };

        control_index.insert(target.control_id.as_str(), widgets.len());
        widgets.push(SortedWidget::derived(place, reads, target.rect, Some(target.rect)));
    }

    assign_items(inputs.items, shown, &mut widgets, content_count);

    let mut indices: Vec<usize> = (0..widgets.len()).collect();

    indices.sort_by_key(|index| (widgets[*index].first_item, *index));

    let mut taken: Vec<Option<SortedWidget>> = widgets.into_iter().map(Some).collect();

    indices.into_iter().filter_map(|index| taken[index].take()).collect()
}

fn assign_items(items: &[DrawItem], shown: &[ShownRegion], widgets: &mut [SortedWidget], content_count: usize) {
    let mut clips: Vec<PointRect> = Vec::new();
    let mut open_clips: Vec<Option<PointRect>> = vec![None; widgets.len()];

    for (position, drawn) in items.iter().enumerate() {
        match drawn {
            DrawItem::ClipPush(rect) => {
                let clipped = clips.last().map_or(Some(*rect), |outer| rect.clipped_to(*outer));

                clips.push(clipped.unwrap_or(PointRect::new(rect.x, rect.y, 0.0, 0.0)));
                continue;
            }
            DrawItem::ClipPop => {
                clips.pop();
                continue;
            }
            _ => {}
        }

        let Some(anchor) = anchor_of(drawn) else { continue };

        let owner = owner_of(anchor, shown, widgets, content_count);
        let clip = clips.last().copied();
        let widget = &mut widgets[owner];

        if open_clips[owner] != clip {
            if open_clips[owner].is_some() {
                widget.marks.push(WidgetMark::Draw(DrawItem::ClipPop));
            }
            if let Some(rect) = clip {
                widget.marks.push(WidgetMark::Draw(DrawItem::ClipPush(rect)));
            }

            open_clips[owner] = clip;
        }

        if let Some(bounds) = drawn_bounds(drawn) {
            let shown_bounds = clip.map_or(Some(bounds), |rect| bounds.clipped_to(rect));

            if let Some(seen) = shown_bounds {
                widget.bounds = widget.bounds.union(seen);
            }
        }

        widget.first_item = widget.first_item.min(position);
        widget.marks.push(WidgetMark::Draw(drawn.clone()));
    }

    for (widget, open) in widgets.iter_mut().zip(open_clips) {
        if open.is_some() {
            widget.marks.push(WidgetMark::Draw(DrawItem::ClipPop));
        }
    }
}

fn owner_of(anchor: RegionPoint, shown: &[ShownRegion], widgets: &[SortedWidget], content_count: usize) -> usize {
    let control = widgets[content_count..]
        .iter()
        .enumerate()
        .filter_map(|(index, widget)| Some((index, widget.hit_rect?)))
        .filter(|(_, rect)| rect.contains(anchor))
        .min_by(|(_, first), (_, second)| (first.width * first.height).total_cmp(&(second.width * second.height)))
        .map(|(index, _)| content_count + index);

    if let Some(index) = control {
        return index;
    }

    let region = region_at(shown, anchor);

    widgets[..content_count].iter().position(|widget| widget.place.region == region).unwrap_or(0)
}

pub(crate) fn node_rect_of(rect: PointRect) -> TreeNodeRect {
    TreeNodeRect { x: rect.x, y: rect.y, width: rect.width, height: rect.height }
}
