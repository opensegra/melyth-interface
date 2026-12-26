use crate::layout::header_side::HeaderSide;
use melyth_screen_values::node_editor_tools::NodeTool;
use std::collections::{BTreeMap, BTreeSet};

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::region_event::{RegionCommand, RegionReply};
use crate::interface_widgets::hit_lookup::find_target_with_widget;
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::default_theme::default_theme;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use crate::tree::kept_region::KeptRegion;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::header_strip::HeaderStrip;
use crate::layout::kept_header::KeptHeader;
use crate::node_editor::canvas_extras::{BackdropPlacement, SweepShape};
use crate::node_editor::canvas_gesture::{
    CIRCLE_RADIUS_POINTS, CanvasGesture, CanvasTransformKind, SweepKind, dragged_link_of,
};

use crate::node_editor::header_rows::lay_out_header;
use crate::node_editor::link_curve::link_points;
use crate::node_editor::node_area_options::NodeAreaOptions;
use crate::node_editor::node_canvas_layout::{CanvasLook, CanvasOverlay, lay_out_canvas};
use crate::node_editor::node_editor_colours::canvas_back;
use crate::node_editor::node_editor_geometry::NodeEditorGeometry;
use crate::node_editor::node_editor_snapshot::{NodeEditorKind, NodeEditorSnapshot, NodeHeaderSnapshot, NodeShape};
use crate::node_editor::node_painter::NodePainter;
use crate::node_editor::node_row_widgets::RowFrame;
use crate::node_editor::node_sidebar_tab::SidebarTab;
use crate::node_editor::node_view::NodeView;
use crate::node_editor::sidebar_layout::{SidebarFrame, lay_out_sidebar};
use crate::node_editor::sidebar_tables::{panels_closed_at_first, sidebar_content, tab_is_shown};
use crate::operations::node_editor_operator::NodeEditorOperator;
use crate::panel_column_drag::PanelColumnDrag;
use crate::panel_column_drag::sorted_panels::sort_panels;
use melyth_connection_values::node_select_mode::SelectMode;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;

use crate::tree::node_id::TreePartId;
use crate::tree::section_cuts::SectionCuts;
use crate::tree::sectioned_part_tree::{SectionReads, SectionedPartTree, SectionsLaidOut};

pub const INSERT_OFFSET_SECONDS: f32 = 0.25;

#[derive(Clone, Debug, PartialEq)]
pub struct InsertAnimation {
    pub offsets: Vec<(i32, f32)>,
    pub elapsed_seconds: f32,
}

#[derive(Clone, PartialEq)]
struct HeaderCacheKey {
    kind: NodeEditorKind,
    tree: Option<u64>,
    header: NodeHeaderSnapshot,
    options: NodeAreaOptions,
    theme: InterfaceTheme,
}

impl HeaderCacheKey {
    fn of(snapshot: &NodeEditorSnapshot, options: &NodeAreaOptions, theme: &InterfaceTheme) -> Self {
        Self {
            kind: snapshot.kind,
            tree: snapshot.tree,
            header: snapshot.header.clone(),
            options: *options,
            theme: *theme,
        }
    }

    fn matches(&self, snapshot: &NodeEditorSnapshot, options: &NodeAreaOptions, theme: &InterfaceTheme) -> bool {
        self.kind == snapshot.kind
            && self.tree == snapshot.tree
            && self.header == snapshot.header
            && self.options == *options
            && self.theme == *theme
    }
}

#[derive(Clone)]
pub struct NodeEditorRegion {
    pub snapshot: NodeEditorSnapshot,
    pub views: BTreeMap<Option<u64>, NodeView>,
    pub shown_zoom: f32,
    pub region_view: RegionView,
    pub pixels_per_point: f32,
    pub options: NodeAreaOptions,
    pub shows_sidebar: bool,
    pub header_side: HeaderSide,
    pub sidebar_tab: SidebarTab,
    pub closed_panels: BTreeSet<String>,
    pub sidebar_scroll_points: f32,
    kept_sidebar: KeptRegion,
    pub panels_drag: PanelColumnDrag,
    pub header_scroll: HeaderStrip,
    pub header_kept: KeptHeader,
    header_cache: Option<HeaderCacheKey>,
    pub behaviour: WidgetBehaviour,
    pub gesture: Option<CanvasGesture>,
    pub one_shot: Option<(SweepKind, SelectMode)>,
    pub pointer: Option<RegionPoint>,
    pub canvas_tooltip: Option<String>,
    pub backdrop_readout: Option<String>,
    pub insert_animation: Option<InsertAnimation>,
    pub gesture_count: u64,
    pub theme: DrawnTheme,
    pub laid_out: LaidOutRegion,
    part_tree: SectionedPartTree,
    pub fresh: bool,
    pub painted: bool,
    values_read_through: Option<u64>,
}

impl Default for NodeEditorRegion {
    fn default() -> Self {
        Self::new()
    }
}

pub fn menu_opened_at(menu: &str, point: RegionPoint) -> RegionReply {
    let below = PointRect { x: point.x, y: point.y, width: 0.0, height: 0.0 };

    RegionReply {
        redraw: true,
        commands: vec![RegionCommand::OpenRecordedMenu { menu: menu.to_owned(), below }],
        ..RegionReply::default()
    }
}

pub fn run_operators(reply: &mut RegionReply, operators: Vec<NodeEditorOperator>) {
    for operator in operators {
        reply.commands.push(RegionCommand::RunOperator { operation: operator.into() });
    }

    reply.redraw = true;
}

fn eased(progress: f32) -> f32 {
    if progress < 0.5 { 4.0 * progress * progress * progress } else { 1.0 - (-2.0 * progress + 2.0).powi(3) / 2.0 }
}

fn insert_candidate(shown: &NodeEditorSnapshot, moving: &[i32]) -> Option<usize> {
    let [node_id] = moving else { return None };

    let node = shown.node(*node_id).filter(|node| node.shape != NodeShape::Frame)?;
    if shown.links.iter().any(|link| link.from_node == *node_id || link.to_node == *node_id) {
        return None;
    }

    shown.links.iter().position(|link| {
        let start = RegionPoint { x: link.from[0], y: -link.from[1] };
        let end = RegionPoint { x: link.to[0], y: -link.to[1] };

        link_points(start, end).iter().any(|point| node.rect.contains(point.x, -point.y))
    })
}

impl NodeEditorRegion {
    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub fn panel_trees(&self) -> Vec<&crate::tree::kept_region::KeptRegion> {
        vec![&self.kept_sidebar]
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.header_scroll.tree()]
    }

    pub fn new() -> Self {
        Self::of_kind(NodeEditorKind::default())
    }

    pub fn of_kind(kind: NodeEditorKind) -> Self {
        Self {
            snapshot: NodeEditorSnapshot { kind, ..NodeEditorSnapshot::default() },
            views: BTreeMap::new(),
            shown_zoom: 1.0,
            region_view: RegionView::default(),
            pixels_per_point: 1.0,
            options: NodeAreaOptions::default(),
            shows_sidebar: false,
            header_side: HeaderSide::Top,
            sidebar_tab: SidebarTab::Node,
            closed_panels: panels_closed_at_first(),
            sidebar_scroll_points: 0.0,
            kept_sidebar: KeptRegion::default(),
            panels_drag: PanelColumnDrag::default(),
            header_scroll: HeaderStrip::default(),
            header_kept: KeptHeader::default(),
            header_cache: None,
            behaviour: WidgetBehaviour::new(),
            gesture: None,
            one_shot: None,
            pointer: None,
            canvas_tooltip: None,
            backdrop_readout: None,
            insert_animation: None,
            gesture_count: 0,
            theme: default_theme(),
            laid_out: LaidOutRegion::default(),
            part_tree: SectionedPartTree::new(TreePartId::NODE),
            fresh: false,
            painted: false,
            values_read_through: None,
        }
    }

    pub fn values_read_through(&self) -> Option<u64> {
        self.values_read_through
    }

    pub fn note_values_read_through(&mut self, revision: u64) {
        self.values_read_through = Some(revision);
    }

    pub fn snapshot(&self) -> &NodeEditorSnapshot {
        &self.snapshot
    }

    pub fn set_theme(&mut self, theme: InterfaceTheme) {
        if theme != *self.theme {
            self.theme = DrawnTheme::holding(theme);
            self.forget_layout();
        }
    }

    pub fn adopt(&mut self, snapshot: NodeEditorSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        self.snapshot = snapshot;
        if !tab_is_shown(self.sidebar_tab, &self.snapshot) {
            self.sidebar_tab = SidebarTab::Node;
        }

        self.forget_layout();
    }

    pub fn options(&self) -> &NodeAreaOptions {
        &self.options
    }

    pub fn set_options(&mut self, options: NodeAreaOptions) {
        if options != self.options {
            self.options = options;
            self.forget_layout();
        }
    }

    pub fn snaps(&self) -> bool {
        self.options.snaps
    }

    pub fn panel_order(&self) -> &[String] {
        self.panels_drag.order()
    }

    pub fn restore_panel_order(&mut self, order: Vec<String>) {
        self.panels_drag.restore(order);
        self.forget_layout();
    }

    pub fn shows_sidebar(&self) -> bool {
        self.shows_sidebar
    }

    pub fn set_header_side(&mut self, side: HeaderSide) {
        if side != self.header_side {
            self.header_side = side;
            self.forget_layout();
        }
    }

    pub fn set_shows_sidebar(&mut self, shows: bool) {
        if shows != self.shows_sidebar {
            self.shows_sidebar = shows;
            self.forget_layout();
        }
    }

    pub fn sidebar_tab(&self) -> SidebarTab {
        self.sidebar_tab
    }

    pub fn set_sidebar_tab(&mut self, tab: SidebarTab) {
        if tab != self.sidebar_tab && tab_is_shown(tab, &self.snapshot) {
            self.sidebar_tab = tab;
            self.sidebar_scroll_points = 0.0;
            self.forget_layout();
        }
    }

    pub fn set_backdrop_readout(&mut self, readout: Option<String>) {
        if readout != self.backdrop_readout {
            self.backdrop_readout = readout;
            self.forget_layout();
        }
    }

    pub fn move_backdrop(&mut self, zoom: f32, offset: [f32; 2]) {
        self.options.backdrop_zoom = zoom.max(0.01);
        self.options.backdrop_offset = offset;
        self.forget_layout();
    }

    pub fn animate_insert_offset(&mut self, offsets: Vec<(i32, f32)>) {
        if offsets.is_empty() {
            return;
        }

        self.insert_animation = Some(InsertAnimation { offsets, elapsed_seconds: 0.0 });
        self.forget_layout();
    }

    pub fn advance_animation(&mut self, elapsed_seconds: f32) -> bool {
        let Some(animation) = self.insert_animation.as_mut() else { return false };

        animation.elapsed_seconds += elapsed_seconds.max(0.0);
        if animation.elapsed_seconds >= INSERT_OFFSET_SECONDS {
            self.insert_animation = None;
        }

        self.forget_layout();

        self.insert_animation.is_some()
    }

    pub fn needs_paint(&self) -> bool {
        !self.fresh || !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        let hovered = self.behaviour.states().hovered;
        let from_widget = hovered
            .and_then(|widget| find_target_with_widget(&self.laid_out.hits, widget))
            .and_then(|target| target.tooltip.as_deref());

        from_widget.or(self.canvas_tooltip.as_deref())
    }

    pub fn geometry(&self) -> NodeEditorGeometry {
        NodeEditorGeometry::of_region(
            self.region_view.width_points,
            self.region_view.height_points,
            self.shows_sidebar,
            self.header_side,
        )
    }

    pub fn canvas_rect(&self) -> PointRect {
        self.geometry().canvas
    }

    pub fn node_view(&self) -> NodeView {
        let canvas = self.geometry().canvas;

        match self.views.get(&self.snapshot.tree) {
            Some(view) => view.moved_to(canvas),
            None => NodeView { zoom: self.shown_zoom, ..NodeView::centred(canvas) },
        }
    }

    pub fn store_view(&mut self, view: NodeView) {
        self.shown_zoom = view.zoom;
        self.views.insert(self.snapshot.tree, view);
        self.forget_layout();
    }

    pub fn shows_backdrop(&self) -> bool {
        self.snapshot.kind == NodeEditorKind::Compositor && self.options.shows_backdrop
    }

    pub fn backdrop_placement(&self) -> Option<BackdropPlacement> {
        let backdrop = self.snapshot.backdrop.as_ref().filter(|_| self.shows_backdrop())?;

        Some(BackdropPlacement::of(
            backdrop,
            self.geometry().canvas,
            self.options.backdrop_zoom,
            self.options.backdrop_offset,
            self.pixels_per_point,
        ))
    }

    pub fn backdrop_points_per_pixel(&self) -> Option<f32> {
        self.backdrop_placement().map(|placement| placement.points_per_pixel())
    }

    pub fn pixels_per_point(&self) -> f32 {
        self.pixels_per_point
    }

    pub fn shows_gizmo(&self) -> bool {
        self.shows_backdrop() && self.options.shows_gizmo && self.options.shows_active_node_gizmo
    }

    pub fn next_gesture(&mut self, base: u64) -> u64 {
        self.gesture_count += 1;

        base + self.gesture_count
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.region_view.width_points || view.height_points != self.region_view.height_points {
            self.region_view.width_points = view.width_points;
            self.region_view.height_points = view.height_points;
            self.forget_layout();
        }
        if self.fresh {
            return &self.laid_out;
        }

        self.rebuild_layout(atlas);
        self.fresh = true;

        &self.laid_out
    }

    pub fn moving_nodes(&self, nodes: &[i32]) -> Vec<i32> {
        if !nodes.is_empty() {
            return nodes.to_vec();
        }

        self.snapshot.nodes.iter().filter(|node| node.selected).map(|node| node.identifier).collect()
    }

    fn shift_nodes(shown: &mut NodeEditorSnapshot, offsets: &BTreeMap<i32, [f32; 2]>) {
        for node in shown.nodes.iter_mut() {
            let Some(offset) = offsets.get(&node.identifier) else { continue };

            node.rect.left += offset[0];
            node.rect.top += offset[1];
            node.rows.iter_mut().for_each(|row| row.top += offset[1]);

            for socket in &mut node.sockets {
                socket.tree_point[0] += offset[0];
                socket.tree_point[1] += offset[1];
            }
        }

        for link in &mut shown.links {
            if let Some(offset) = offsets.get(&link.from_node) {
                link.from = [link.from[0] + offset[0], link.from[1] + offset[1]];
            }
            if let Some(offset) = offsets.get(&link.to_node) {
                link.to = [link.to[0] + offset[0], link.to[1] + offset[1]];
            }
        }
    }

    fn transform_offsets(
        &self,
        kind: CanvasTransformKind,
        start: RegionPoint,
        centre: RegionPoint,
        centre_tree: [f32; 2],
        pointer: RegionPoint,
    ) -> BTreeMap<i32, [f32; 2]> {
        let start_from = [start.x - centre.x, start.y - centre.y];
        let now_from = [pointer.x - centre.x, pointer.y - centre.y];
        let angle = start_from[1].atan2(start_from[0]) - now_from[1].atan2(now_from[0]);
        let scale = now_from[0].hypot(now_from[1]) / start_from[0].hypot(start_from[1]).max(1.0);
        let (sine, cosine) = angle.sin_cos();

        self.snapshot
            .nodes
            .iter()
            .filter(|node| node.selected)
            .map(|node| {
                let relative = [node.rect.left - centre_tree[0], node.rect.top - centre_tree[1]];
                let moved = match kind {
                    CanvasTransformKind::Rotate => {
                        [relative[0] * cosine - relative[1] * sine, relative[0] * sine + relative[1] * cosine]
                    }
                    CanvasTransformKind::Scale => [relative[0] * scale, relative[1] * scale],
                };

                (node.identifier, [moved[0] - relative[0], moved[1] - relative[1]])
            })
            .collect()
    }

    pub fn shown_snapshot(&self) -> Option<NodeEditorSnapshot> {
        let mut offsets: BTreeMap<i32, [f32; 2]> = BTreeMap::new();

        if let Some(animation) = &self.insert_animation {
            let remaining = 1.0 - eased((animation.elapsed_seconds / INSERT_OFFSET_SECONDS).clamp(0.0, 1.0));
            for (node, by) in &animation.offsets {
                offsets.insert(*node, [-by * remaining, 0.0]);
            }
        }

        let mut resized = None;

        match &self.gesture {
            Some(CanvasGesture::Moving { offset, nodes, .. }) => {
                for node in self.moving_nodes(nodes) {
                    offsets.insert(node, *offset);
                }
            }
            Some(CanvasGesture::Transforming { kind, start, centre, centre_tree, pointer }) => {
                offsets.extend(self.transform_offsets(*kind, *start, *centre, *centre_tree, *pointer));
            }
            Some(CanvasGesture::Resizing { node, start_width, width, .. }) => {
                resized = Some((*node, *start_width, *width))
            }
            _ => {}
        }

        if offsets.is_empty() && resized.is_none() {
            return None;
        }

        let mut shown = self.snapshot.clone();

        Self::shift_nodes(&mut shown, &offsets);
        if let Some((node, start_width, width)) = resized {
            let grown = width - start_width;

            if let Some(found) = shown.nodes.iter_mut().find(|found| found.identifier == node) {
                found.rect.width = width;
                found
                    .sockets
                    .iter_mut()
                    .filter(|socket| !socket.is_input)
                    .for_each(|socket| socket.tree_point[0] += grown);
            }

            for link in shown.links.iter_mut().filter(|link| link.from_node == node) {
                link.from[0] += grown;
            }
        }

        Some(shown)
    }

    pub fn insert_link(&self, shown: &NodeEditorSnapshot) -> Option<usize> {
        let Some(CanvasGesture::Moving { nodes, .. }) = &self.gesture else { return None };

        insert_candidate(shown, &self.moving_nodes(nodes))
    }

    fn canvas_overlay(&self, view: &NodeView, shown: &NodeEditorSnapshot) -> CanvasOverlay {
        let sweep = match &self.gesture {
            Some(CanvasGesture::Sweeping { kind, points, .. }) if *kind != SweepKind::Circle => {
                Some(SweepShape { kind: *kind, points: points.clone() })
            }
            _ => None,
        };
        let circling = matches!(self.gesture, Some(CanvasGesture::Sweeping { kind: SweepKind::Circle, .. }))
            || (self.gesture.is_none() && self.options.tool == NodeTool::SelectCircle);

        CanvasOverlay {
            sweep,
            circle: self.pointer.filter(|_| circling).map(|centre| (centre, CIRCLE_RADIUS_POINTS)),
            dragged_link: self.gesture.as_ref().and_then(|gesture| dragged_link_of(gesture, view)),
            insert_link: self.insert_link(shown),
            grabbed_handle: match &self.gesture {
                Some(CanvasGesture::DraggingGizmo { handle, .. }) => Some(handle.clone()),
                _ => None,
            },
            readout: self.backdrop_readout.clone(),
            annotations: self.annotation_lines(view),
        }
    }

    fn rebuild_layout(&mut self, atlas: &mut TextMeasure) {
        let geometry = self.geometry();
        let view = self.node_view();
        let shown_override = self.shown_snapshot();
        let shown = shown_override.as_ref().unwrap_or(&self.snapshot);
        let mut draw = std::mem::take(&mut self.laid_out.draw);
        let mut hits = std::mem::take(&mut self.laid_out.hits);

        draw.items.clear();
        draw.background = Some(canvas_back());
        hits.targets.clear();

        let overlay = self.canvas_overlay(&view, shown);
        let overlays = self.options.shows_overlays;
        let look = CanvasLook {
            shows_wire_colours: overlays && self.options.shows_wire_colours,
            shows_context_path: overlays && self.options.shows_context_path,
            shows_reroute_labels: overlays && self.options.shows_reroute_labels,
            shows_timings: overlays
                && self.options.shows_timings
                && matches!(shown.kind, NodeEditorKind::GeometryNodes | NodeEditorKind::Compositor),
            shows_named_attributes: overlays
                && self.options.shows_named_attributes
                && shown.kind == NodeEditorKind::GeometryNodes,
            shows_preview_toggles: overlays && self.options.shows_previews && shown.kind == NodeEditorKind::Shader,
            shows_previews: overlays
                && self.options.shows_previews
                && shown.kind == NodeEditorKind::Shader
                && !shown.header.inside_group,
            backdrop: self.backdrop_placement(),
            shows_gizmo: self.shows_gizmo(),
        };
        let states = self.behaviour.states();
        let mut cuts = SectionCuts::default();
        let header_changed = self.header_kept.is_empty()
            || self.header_cache.as_ref().is_none_or(|cached| !cached.matches(shown, &self.options, &self.theme));

        {
            let mut painter = NodePainter::new(&mut draw, &mut hits, atlas, &self.theme, states);
            let frame = RowFrame { view: &view, references: &shown.references, visible: geometry.canvas };

            lay_out_canvas(&mut painter, shown, &frame, &overlay, &look);
            cuts.cut(RegionType::Window, painter.draw.items.len(), painter.hits.targets.len());
            lay_out_header(
                &mut painter,
                geometry.header,
                shown,
                &self.options,
                &mut self.header_scroll,
                &mut self.header_kept,
                header_changed,
            );
            cuts.cut(RegionType::Header, painter.draw.items.len(), painter.hits.targets.len());
        }

        if header_changed {
            self.header_cache = Some(HeaderCacheKey::of(shown, &self.options, &self.theme));
        }

        let content_height_points = if let Some(sidebar) = geometry.sidebar {
            let mut content = sidebar_content(shown, self.sidebar_tab, &self.options, &self.closed_panels);

            sort_panels(&mut content.layout, &self.panels_drag);

            let frame = SidebarFrame {
                rect: sidebar,
                scroll_y_points: self.sidebar_scroll_points,
                theme: &self.theme,
                states,
                tab: self.sidebar_tab,
            };
            let content_height =
                lay_out_sidebar(shown, &content, &frame, (atlas, &mut self.kept_sidebar), &mut draw, &mut hits);

            cuts.cut(RegionType::Ui, draw.items.len(), hits.targets.len());

            content_height
        } else {
            self.region_view.height_points
        };

        let widgets = self.header_scroll.tree().widget_reads().chain(self.kept_sidebar.widget_reads());
        let reads = SectionReads::of(widgets, &|region| self.reads_of(region));
        let sections = cuts.into_sections();
        let laid = SectionsLaidOut { draws: &draw.items, targets: &hits.targets, sections: &sections };

        self.part_tree.show_canvas(true);
        self.part_tree.adopt_sections(laid, &|region, target| reads.reads_of(region, target));
        self.laid_out = LaidOutRegion { draw, hits, content_height_points };
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        self.forget_layout();
    }

    pub fn set_shows_menus(&mut self, shows_menus: bool) {
        if shows_menus == self.options.shows_menus {
            return;
        }

        self.options.shows_menus = shows_menus;
        self.forget_layout();
    }

    pub fn forget_layout(&mut self) {
        self.fresh = false;
        self.painted = false;
    }
}
