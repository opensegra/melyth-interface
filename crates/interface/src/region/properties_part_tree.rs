use std::collections::{HashMap, HashSet};

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::components::widget_mark::WidgetMark;
use crate::fields::panel_field::{FIELD_KEY_OWNER, PanelField};
use crate::hit_path::hit_list::HitTarget;
use crate::layout::leaf_paint_context::LeafPaintContext;
use crate::layout::recorded_leaf::RecordedLeaf;
use crate::layout::recorded_region::RecordedRegion;
use crate::layout::region_frame::RegionType;
use crate::panels::panel_row::PanelLayout;
use crate::region::draw_translation::{moved_item, moved_target};
use crate::tree::blast_radius::BlastRadius;
use crate::tree::interface_node::InterfaceNodeKind;
use crate::tree::interface_tree::{InterfaceTree, NO_READ_KEYS};
use crate::tree::interface_tree_error::InterfaceTreeError;
use crate::tree::node_id::{InterfaceNodeId, NO_NODE_INDEX, TreePartId};
use crate::tree::node_rect::TreeNodeRect;
use crate::tree::region_tree::RegionPiece;
use crate::tree::widget_reads::WidgetReads;

const UNBUILT_NODE: InterfaceNodeId = InterfaceNodeId { index: NO_NODE_INDEX, generation: 0 };

#[derive(Clone, Debug, PartialEq)]
pub struct PlacedPanel {
    pub id: String,
    pub layout: PanelLayout,
    pub top_points: f32,
    pub height_points: f32,
    pub node: InterfaceNodeId,
    pub body: InterfaceNodeId,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecordedPanel {
    pub layout: PanelLayout,
    pub top_points: f32,
    pub recorded: RecordedRegion,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PanelPlan {
    Kept { position: usize },
    Recorded(Box<RecordedPanel>),
}

#[derive(Clone, Copy)]
pub struct ChromeLaidOut<'laid> {
    pub draws: &'laid [DrawItem],
    pub targets: &'laid [HitTarget],
    pub moved_by: RegionPoint,
}

impl ChromeLaidOut<'static> {
    pub const EMPTY: ChromeLaidOut<'static> =
        ChromeLaidOut { draws: &[], targets: &[], moved_by: RegionPoint { x: 0.0, y: 0.0 } };
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComposedPart {
    pub draws: Vec<DrawItem>,
    pub targets: Vec<HitTarget>,
    pub window_draws: Vec<DrawItem>,
    pub window_targets: Vec<HitTarget>,
}

#[derive(Clone)]
pub struct PropertiesPartTree {
    tree: InterfaceTree<RegionPiece>,
    area: InterfaceNodeId,
    header: InterfaceNodeId,
    navigation_bar: InterfaceNodeId,
    window: InterfaceNodeId,
    context_panel: Option<InterfaceNodeId>,
    panels: Vec<PlacedPanel>,
    panel_nodes: HashMap<String, InterfaceNodeId>,
    widget_reads: HashMap<InterfaceNodeId, WidgetReads>,
    widget_paths: HashMap<InterfaceNodeId, String>,
    panel_builds: u64,
}

impl Default for PropertiesPartTree {
    fn default() -> Self {
        PropertiesPartTree::new()
    }
}

impl PropertiesPartTree {
    pub fn new() -> PropertiesPartTree {
        let mut tree = InterfaceTree::with_capacity(512);
        let regions = skeleton_of(&mut tree);
        let (area, window, header, navigation_bar) =
            regions.unwrap_or((UNBUILT_NODE, UNBUILT_NODE, UNBUILT_NODE, UNBUILT_NODE));

        PropertiesPartTree {
            tree,
            area,
            header,
            navigation_bar,
            window,
            context_panel: None,
            panels: Vec::new(),
            panel_nodes: HashMap::new(),
            widget_reads: HashMap::new(),
            widget_paths: HashMap::new(),
            panel_builds: 0,
        }
    }

    pub fn tree(&self) -> &InterfaceTree<RegionPiece> {
        &self.tree
    }

    pub fn area(&self) -> InterfaceNodeId {
        self.area
    }

    pub fn region_node(&self, region: RegionType) -> Option<InterfaceNodeId> {
        match region {
            RegionType::Header => Some(self.header),
            RegionType::NavigationBar => Some(self.navigation_bar),
            RegionType::Window => Some(self.window),
            _ => None,
        }
    }

    pub fn panels(&self) -> &[PlacedPanel] {
        &self.panels
    }

    pub fn panel_node(&self, id: &str) -> Option<InterfaceNodeId> {
        self.panel_nodes.get(id).copied()
    }

    pub fn context_panel(&self) -> Option<InterfaceNodeId> {
        self.context_panel
    }

    pub fn panel_builds(&self) -> u64 {
        self.panel_builds
    }

    pub fn children_of(&self, parent: InterfaceNodeId) -> Vec<InterfaceNodeId> {
        let Ok(node) = self.tree.node(parent) else { return Vec::new() };

        let mut children = Vec::new();
        let mut child = node.first_child;

        while child != NO_NODE_INDEX {
            let held = &self.tree.nodes[child as usize];

            children.push(InterfaceNodeId { index: child, generation: held.generation });
            child = held.next_sibling;
        }

        children
    }

    pub fn widget_path(&self, widget: InterfaceNodeId) -> Option<&str> {
        self.widget_paths.get(&widget).map(String::as_str)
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

    pub fn widget_reads(&self) -> impl Iterator<Item = &WidgetReads> + '_ {
        self.widget_reads.values()
    }

    pub fn replace_chrome(
        &mut self,
        region: RegionType,
        laid: ChromeLaidOut<'_>,
        reads_of: &dyn Fn(&HitTarget) -> Vec<FieldKey>,
    ) -> BlastRadius {
        let Some(parent) = self.region_node(region).filter(|_| region != RegionType::Window) else {
            return BlastRadius::default();
        };

        let mut radius = self.clear_children(parent);

        radius.add(self.add_chrome_widgets(parent, laid, reads_of).unwrap_or_default());
        self.forget_freed_widgets();

        radius
    }

    pub fn replace_context_panel(
        &mut self,
        laid: ChromeLaidOut<'_>,
        reads_of: &dyn Fn(&HitTarget) -> Vec<FieldKey>,
    ) -> BlastRadius {
        let mut radius = BlastRadius::default();

        if let Some(held) = self.context_panel.take()
            && let Ok(removed) = self.tree.remove_subtree(held)
        {
            radius.add(removed);
        }

        if !laid.draws.is_empty() || !laid.targets.is_empty() {
            let added = self.tree.add_container(self.window, InterfaceNodeKind::Panel, TreePartId::PROPERTIES);

            if let Ok(panel) = added {
                self.context_panel = Some(panel);
                radius.add(self.add_chrome_widgets(panel, laid, reads_of).unwrap_or_default());
            }
        }

        self.tree.regions_to_lay_out.clear();
        self.forget_freed_widgets();

        radius
    }

    pub fn clear_panels(&mut self) -> BlastRadius {
        let mut radius = BlastRadius::default();

        self.panel_nodes.clear();

        for panel in std::mem::take(&mut self.panels) {
            if let Ok(removed) = self.tree.remove_subtree(panel.node) {
                radius.add(removed);
            }
        }

        self.tree.regions_to_lay_out.clear();
        self.forget_freed_widgets();

        radius
    }

    pub fn adopt_panels(
        &mut self,
        plans: Vec<PanelPlan>,
        reads_of_path: &dyn Fn(&str) -> Vec<FieldKey>,
    ) -> BlastRadius {
        let mut radius = BlastRadius::default();
        let kept: HashSet<usize> = plans
            .iter()
            .filter_map(|plan| match plan {
                PanelPlan::Kept { position } => Some(*position),
                PanelPlan::Recorded(_) => None,
            })
            .collect();
        let mut held: Vec<Option<PlacedPanel>> = std::mem::take(&mut self.panels).into_iter().map(Some).collect();

        for (position, panel) in held.iter_mut().enumerate() {
            if kept.contains(&position) {
                continue;
            }

            if let Some(dropped) = panel.take()
                && let Ok(removed) = self.tree.remove_subtree(dropped.node)
            {
                radius.add(removed);
            }
        }

        let mut placed = Vec::with_capacity(plans.len());

        for plan in plans {
            match plan {
                PanelPlan::Kept { position } => {
                    if let Some(panel) = held.get_mut(position).and_then(Option::take) {
                        placed.push(panel);
                    }
                }
                PanelPlan::Recorded(recorded) => {
                    if let Ok(panel) = self.add_panel(*recorded, reads_of_path) {
                        placed.push(panel);
                        self.panel_builds += 1;
                    }
                }
            }
        }

        for leftover in held.into_iter().flatten() {
            if let Ok(removed) = self.tree.remove_subtree(leftover.node) {
                radius.add(removed);
            }
        }

        self.panel_nodes = placed.iter().map(|panel| (panel.id.clone(), panel.node)).collect();
        self.panels = placed;
        self.tree.regions_to_lay_out.clear();
        self.forget_freed_widgets();

        radius
    }

    pub fn apply_changes(&mut self, changed: &[FieldKey], context: &mut LeafPaintContext<'_>) -> BlastRadius {
        if changed.is_empty() {
            return BlastRadius::default();
        }

        let radius = self.tree.apply_change_set(changed, |_, _, _| {}, context);

        self.tree.regions_to_lay_out.clear();

        radius
    }

    pub fn window_content_height_points(&self) -> f32 {
        self.panels.last().map_or(0.0, |panel| panel.top_points + panel.height_points)
    }

    pub fn composed(&self, content_origin: RegionPoint, rail_frame: PointRect) -> ComposedPart {
        let mut composed = ComposedPart::default();
        let mut rail = (Vec::new(), Vec::new());
        let mut header = (Vec::new(), Vec::new());
        let mut context = (Vec::new(), Vec::new());

        for panel in &self.panels {
            self.collect_marks(panel.node, &mut composed.window_draws, &mut composed.window_targets);
        }

        self.collect_marks(self.header, &mut header.0, &mut header.1);
        self.collect_marks(self.navigation_bar, &mut rail.0, &mut rail.1);
        if let Some(panel) = self.context_panel {
            self.collect_marks(panel, &mut context.0, &mut context.1);
        }

        composed.draws.reserve(composed.window_draws.len() + header.0.len() + context.0.len() + rail.0.len() + 2);
        composed.draws.extend(composed.window_draws.iter().map(|drawn| moved_item(drawn, content_origin)));
        composed.draws.append(&mut header.0);
        composed.draws.extend(context.0.iter().map(|drawn| moved_item(drawn, content_origin)));
        if !rail.0.is_empty() {
            composed.draws.push(DrawItem::ClipPush(rail_frame));
            composed.draws.append(&mut rail.0);
            composed.draws.push(DrawItem::ClipPop);
        }

        composed.targets.reserve(composed.window_targets.len() + rail.1.len() + header.1.len() + context.1.len());
        composed.targets.append(&mut rail.1);
        composed.targets.append(&mut header.1);
        composed.targets.extend(context.1.iter().map(|target| moved_target(target, content_origin)));
        composed.targets.extend(composed.window_targets.iter().map(|target| moved_target(target, content_origin)));

        composed
    }

    fn collect_marks(&self, node: InterfaceNodeId, draws: &mut Vec<DrawItem>, targets: &mut Vec<HitTarget>) {
        let Ok(held) = self.tree.node(node) else { return };

        if held.kind == InterfaceNodeKind::Widget {
            for mark in self.tree.instances_of(node.index) {
                match mark {
                    WidgetMark::Draw(drawn) => draws.push(drawn.clone()),
                    WidgetMark::Hit(target) => targets.push(target.as_ref().clone()),
                    WidgetMark::Empty => {}
                }
            }

            return;
        }

        let mut child = held.first_child;

        while child != NO_NODE_INDEX {
            let held_child = &self.tree.nodes[child as usize];
            let child_id = InterfaceNodeId { index: child, generation: held_child.generation };

            self.collect_marks(child_id, draws, targets);
            child = held_child.next_sibling;
        }
    }

    fn clear_children(&mut self, parent: InterfaceNodeId) -> BlastRadius {
        let mut radius = BlastRadius::default();
        let mut child = self.tree.node(parent).map_or(NO_NODE_INDEX, |node| node.first_child);

        while child != NO_NODE_INDEX {
            let held_child = &self.tree.nodes[child as usize];
            let next = held_child.next_sibling;
            let child_id = InterfaceNodeId { index: child, generation: held_child.generation };

            if let Ok(removed) = self.tree.remove_subtree(child_id) {
                radius.add(removed);
            }

            child = next;
        }

        self.tree.regions_to_lay_out.clear();

        radius
    }

    fn forget_freed_widgets(&mut self) {
        let tree = &self.tree;

        self.widget_reads.retain(|widget, _| tree.node(*widget).is_ok());
        self.widget_paths.retain(|widget, _| tree.node(*widget).is_ok());
    }

    fn add_chrome_widgets(
        &mut self,
        parent: InterfaceNodeId,
        laid: ChromeLaidOut<'_>,
        reads_of: &dyn Fn(&HitTarget) -> Vec<FieldKey>,
    ) -> Result<BlastRadius, InterfaceTreeError> {
        let mut radius = BlastRadius::default();
        let backdrop: Vec<WidgetMark> =
            laid.draws.iter().map(|drawn| WidgetMark::Draw(moved_item(drawn, laid.moved_by))).collect();

        if !backdrop.is_empty() {
            let widget = self.tree.add_widget(
                parent,
                TreePartId::PROPERTIES,
                RegionPiece::Decoration { marks: backdrop.clone() },
                NO_READ_KEYS,
            )?;

            radius.add(self.tree.seat_painted(widget, TreeNodeRect::default(), &backdrop));
        }

        for target in laid.targets {
            let moved = moved_target(target, laid.moved_by);
            let reads = reads_of(target);
            let marks = vec![WidgetMark::Hit(Box::new(moved.clone()))];
            let widget = self.tree.add_widget(
                parent,
                TreePartId::PROPERTIES,
                RegionPiece::Decoration { marks: marks.clone() },
                &reads,
            )?;

            radius.add(self.tree.seat_painted(widget, node_rect_of(moved.rect), &marks));
            self.widget_reads.insert(widget, widget_reads_of(&moved.control_id, &reads));
        }

        Ok(radius)
    }

    fn add_panel(
        &mut self,
        panel: RecordedPanel,
        reads_of_path: &dyn Fn(&str) -> Vec<FieldKey>,
    ) -> Result<PlacedPanel, InterfaceTreeError> {
        let RecordedPanel { layout, top_points, recorded } = panel;
        let RecordedRegion { laid_out, leaves } = recorded;
        let node = self.tree.add_container(self.window, InterfaceNodeKind::Panel, TreePartId::PROPERTIES)?;
        let body = self.tree.add_container(node, InterfaceNodeKind::Layout, TreePartId::PROPERTIES)?;
        let mut cursor = (0, 0);

        for leaf in leaves {
            let gap = (cursor.0..leaf.draw_range.start, cursor.1..leaf.hit_range.start);

            self.add_panel_decoration(body, &laid_out.draw.items[gap.0], &laid_out.hits.targets[gap.1])?;
            cursor = (leaf.draw_range.end, leaf.hit_range.end);
            self.add_panel_leaf(
                body,
                leaf,
                (laid_out.draw.items.as_slice(), &laid_out.hits.targets[..]),
                reads_of_path,
            )?;
        }

        let tail = (cursor.0..laid_out.draw.items.len(), cursor.1..laid_out.hits.targets.len());

        self.add_panel_decoration(body, &laid_out.draw.items[tail.0], &laid_out.hits.targets[tail.1])?;

        Ok(PlacedPanel {
            id: layout.id.clone(),
            layout,
            top_points,
            height_points: laid_out.content_height_points,
            node,
            body,
        })
    }

    fn add_panel_decoration(
        &mut self,
        body: InterfaceNodeId,
        draws: &[DrawItem],
        targets: &[HitTarget],
    ) -> Result<(), InterfaceTreeError> {
        if draws.is_empty() && targets.is_empty() {
            return Ok(());
        }

        let marks: Vec<WidgetMark> =
            draws.iter().cloned().map(WidgetMark::Draw).chain(targets.iter().map(|target| WidgetMark::Hit(Box::new(target.clone())))).collect();
        let widget = self.tree.add_widget(
            body,
            TreePartId::PROPERTIES,
            RegionPiece::Decoration { marks: marks.clone() },
            NO_READ_KEYS,
        )?;

        self.tree.seat_painted(widget, TreeNodeRect::default(), &marks);

        Ok(())
    }

    fn add_panel_leaf(
        &mut self,
        body: InterfaceNodeId,
        leaf: RecordedLeaf,
        (draws, targets): (&[DrawItem], &[HitTarget]),
        reads_of_path: &dyn Fn(&str) -> Vec<FieldKey>,
    ) -> Result<(), InterfaceTreeError> {
        let marks: Vec<WidgetMark> = draws[leaf.draw_range.clone()]
            .iter()
            .cloned()
            .map(WidgetMark::Draw)
            .chain(targets[leaf.hit_range.clone()].iter().map(|target| WidgetMark::Hit(Box::new(target.clone()))))
            .collect();
        let field = leaf.leaf.property_field().cloned();
        let mut reads: Vec<FieldKey> = field.iter().map(|shown| FieldKey::whole(PanelField::key(shown))).collect();

        if let Some(shown) = &field {
            reads.extend(reads_of_path(shown.path()));
        }

        let control_id = targets[leaf.hit_range.clone()].first().map(|target| target.control_id.clone());
        let rect = node_rect_of(leaf.rect);
        let widget =
            self.tree.add_widget(body, TreePartId::PROPERTIES, RegionPiece::Leaf { recorded: Box::new(leaf) }, &reads)?;

        self.tree.seat_painted(widget, rect, &marks);

        if let Some(shown) = field {
            self.widget_paths.insert(widget, shown.into_path());
        }
        if let Some(control_id) = control_id {
            self.widget_reads.insert(widget, widget_reads_of(&control_id, &reads));
        }

        Ok(())
    }
}

fn skeleton_of(
    tree: &mut InterfaceTree<RegionPiece>,
) -> Result<(InterfaceNodeId, InterfaceNodeId, InterfaceNodeId, InterfaceNodeId), InterfaceTreeError> {
    let window_node = tree.add_window(TreePartId::PROPERTIES);
    let workspace = tree.add_container(window_node, InterfaceNodeKind::Workspace, TreePartId::PROPERTIES)?;
    let area = tree.add_container(workspace, InterfaceNodeKind::Area, TreePartId::PROPERTIES)?;
    let window = tree.add_container(area, InterfaceNodeKind::Region, TreePartId::PROPERTIES)?;
    let header = tree.add_container(area, InterfaceNodeKind::Region, TreePartId::PROPERTIES)?;
    let navigation_bar = tree.add_container(area, InterfaceNodeKind::Region, TreePartId::PROPERTIES)?;

    Ok((area, window, header, navigation_bar))
}

fn widget_reads_of(control_id: &str, reads: &[FieldKey]) -> WidgetReads {
    let mut keys: Vec<DataKey> =
        reads.iter().map(|read| read.key).filter(|key| key.owner_id != FIELD_KEY_OWNER).collect();

    keys.sort_unstable();
    keys.dedup();

    WidgetReads { control_id: control_id.to_owned(), reads: keys }
}

fn node_rect_of(rect: PointRect) -> TreeNodeRect {
    TreeNodeRect { x: rect.x, y: rect.y, width: rect.width, height: rect.height }
}
