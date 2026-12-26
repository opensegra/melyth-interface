use crate::hit_path::region_event::{KeyModifiers, RegionCommand, RegionEvent, RegionReply};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_screen_values::node_editor_tools::NodeTool;

use crate::node_editor::canvas_extras::fitted_backdrop_zoom;
use crate::node_editor::canvas_gesture::{CanvasGesture, CanvasTransformKind, LazyConnectKind, SweepKind};
use crate::node_editor::canvas_hit_test::{CanvasSpot, locate_canvas_spot};
use crate::node_editor::node_editor_geometry::NodeEditorGeometry;
use crate::node_editor::node_editor_region::{NodeEditorRegion, menu_opened_at, run_operators};
use crate::node_editor::node_editor_snapshot::{DrawnNode, NodeShape, TreeRect};
use crate::node_editor::node_value_path::{NodeValuePath, ViewOption};
use crate::node_editor::node_view::{NodeView, WHEEL_ZOOM_STEP};
use crate::node_editor::node_view_navigation::{BACKDROP_ZOOM_STEP, NodeViewNavigation};

use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::new_node::NewNode;
use crate::operations::node_editor_operator::{NodeEditorOperator, NodeEditorViewOperation, PathTool};
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::rigging::part_selection::SelectAllAction;
use melyth_connection_values::node_select_mode::SelectMode;
use melyth_foundation::names::name_words::leads_with;
use melyth_foundation::names::name_words::words_after;
use melyth_foundation::names::name_words::words_before;
use melyth_foundation::raster::DisplayChannels;

const KEY_ZOOM_FACTOR: f32 = 1.25;
const VIEWER_SHORTCUT_SET: &str = "node.viewer_shortcut_set.";
const VIEWER_SHORTCUT_GET: &str = "node.viewer_shortcut_get.";

fn command_held(modifiers: KeyModifiers) -> bool {
    modifiers.command || modifiers.control
}

fn redraw() -> RegionReply {
    RegionReply { redraw: true, ..RegionReply::default() }
}

fn running(operators: Vec<NodeEditorOperator>) -> RegionReply {
    let mut reply = RegionReply::default();

    run_operators(&mut reply, operators);

    reply
}

impl NodeEditorRegion {
    pub fn view_flag(&self, option: ViewOption) -> bool {
        match option {
            ViewOption::Snap => self.options.snaps,
            ViewOption::Annotations => self.options.shows_annotations,
            ViewOption::Overlays => self.options.shows_overlays,
            ViewOption::WireColours => self.options.shows_wire_colours,
            ViewOption::ContextPath => self.options.shows_context_path,
            ViewOption::RerouteLabels => self.options.shows_reroute_labels,
            ViewOption::Timings => self.options.shows_timings,
            ViewOption::NamedAttributes => self.options.shows_named_attributes,
            ViewOption::Previews => self.options.shows_previews,
            ViewOption::PreviewShape => self.options.previews_are_flat,
            ViewOption::Backdrop => self.options.shows_backdrop,
            ViewOption::Gizmo => self.options.shows_gizmo,
            ViewOption::ActiveNodeGizmo => self.options.shows_active_node_gizmo,
            ViewOption::BackdropChannels | ViewOption::BackdropZoom | ViewOption::BackdropOffset | ViewOption::Tool => {
                false
            }
        }
    }

    pub fn set_view_value(&mut self, option: ViewOption, shown: &ShownValue) {
        let options = &mut self.options;

        match (option, shown) {
            (ViewOption::Snap, ShownValue::Flag(flag)) => options.snaps = *flag,
            (ViewOption::Overlays, ShownValue::Flag(flag)) => options.shows_overlays = *flag,
            (ViewOption::Annotations, ShownValue::Flag(flag)) => options.shows_annotations = *flag,
            (ViewOption::WireColours, ShownValue::Flag(flag)) => options.shows_wire_colours = *flag,
            (ViewOption::ContextPath, ShownValue::Flag(flag)) => options.shows_context_path = *flag,
            (ViewOption::RerouteLabels, ShownValue::Flag(flag)) => options.shows_reroute_labels = *flag,
            (ViewOption::Timings, ShownValue::Flag(flag)) => options.shows_timings = *flag,
            (ViewOption::NamedAttributes, ShownValue::Flag(flag)) => options.shows_named_attributes = *flag,
            (ViewOption::Previews, ShownValue::Flag(flag)) => options.shows_previews = *flag,
            (ViewOption::PreviewShape, ShownValue::Flag(flag)) => options.previews_are_flat = *flag,
            (ViewOption::PreviewShape, ShownValue::Choice(choice)) => options.previews_are_flat = choice == "FLAT",
            (ViewOption::Backdrop, ShownValue::Flag(flag)) => options.shows_backdrop = *flag,
            (ViewOption::Gizmo, ShownValue::Flag(flag)) => options.shows_gizmo = *flag,
            (ViewOption::ActiveNodeGizmo, ShownValue::Flag(flag)) => options.shows_active_node_gizmo = *flag,
            (ViewOption::BackdropChannels, ShownValue::Choice(choice)) => {
                options.backdrop_channels = DisplayChannels::of_word(choice).unwrap_or_default();
            }
            (ViewOption::BackdropZoom, ShownValue::Real(zoom)) => options.backdrop_zoom = (*zoom as f32).max(0.01),
            (ViewOption::BackdropOffset, ShownValue::Reals(offset)) => {
                options.backdrop_offset =
                    [offset.first().copied().unwrap_or(0.0) as f32, offset.get(1).copied().unwrap_or(0.0) as f32];
            }
            (ViewOption::Tool, ShownValue::Choice(choice)) => {
                options.tool = NodeTool::of_word(choice).unwrap_or_default()
            }
            _ => {}
        }

        self.forget_layout();
    }

    fn run_local_operator(&mut self, operation: &PressedOperation) -> bool {
        match operation {
            PressedOperation::NodeEditorView(NodeEditorViewOperation::ShowSidebarTab(tab)) => {
                self.set_sidebar_tab(*tab)
            }
            PressedOperation::NodeEditorView(NodeEditorViewOperation::ToggleSidebar) => {
                self.set_shows_sidebar(!self.shows_sidebar);
            }
            PressedOperation::Operator { operator: OperatorId::NODE_BACKIMAGE_MOVE, choice } if choice.is_empty() => {
                self.start_backdrop_move();
            }
            PressedOperation::Operator { operator: OperatorId::NODE_BACKIMAGE_FIT, choice } if choice.is_empty() => {
                self.fit_backdrop()
            }
            _ => return false,
        }

        true
    }

    fn keep_outward_command(&mut self, command: RegionCommand) -> Option<RegionCommand> {
        match command {
            RegionCommand::SetProperty { field: path, value: set_to, gesture } => match NodeValuePath::parse(&path) {
                Some(NodeValuePath::View(option)) => {
                    self.set_view_value(option, &set_to);
                    None
                }
                _ => Some(RegionCommand::SetProperty { field: path, value: set_to, gesture }),
            },
            RegionCommand::TogglePanel { id } => {
                if !self.closed_panels.remove(&id) {
                    self.closed_panels.insert(id);
                }

                self.forget_layout();

                None
            }
            RegionCommand::RunOperator { operation } if self.run_local_operator(&operation) => None,
            other => Some(other),
        }
    }

    pub fn respond_with_widgets(&mut self, event: &RegionEvent) -> RegionReply {
        let states_before = self.behaviour.states().clone();
        let mut reply = self.behaviour.respond(event, &self.laid_out.hits);
        let commands = std::mem::take(&mut reply.commands);

        reply.commands = commands.into_iter().filter_map(|command| self.keep_outward_command(command)).collect();

        if &states_before != self.behaviour.states() || !self.fresh {
            self.forget_layout();
            reply.redraw = true;
        }
        if reply.tooltip.is_none() {
            reply.tooltip = self.canvas_tooltip.clone();
        }

        reply
    }

    fn pointer_or_centre(&self) -> RegionPoint {
        let canvas = self.geometry().canvas;

        self.pointer
            .filter(|point| canvas.contains(*point))
            .unwrap_or(RegionPoint { x: canvas.x + 0.5 * canvas.width, y: canvas.y + 0.5 * canvas.height })
    }

    pub fn start_modal_move(&mut self) -> RegionReply {
        self.start_move(false, false)
    }

    pub fn place_new_node(&mut self, node: NewNode) -> RegionReply {
        if self.snapshot.tree.is_none() {
            return RegionReply::default();
        }

        let mut reply = running(vec![NodeEditorOperator::AddNew { node, location: Some(self.paste_location()) }]);

        reply.commands.extend(self.start_move(false, true).commands);

        reply
    }

    fn start_move(&mut self, detach_links: bool, added: bool) -> RegionReply {
        let pointer = self.pointer_or_centre();

        self.gesture = Some(CanvasGesture::Moving {
            start: pointer,
            offset: [0.0, 0.0],
            nodes: Vec::new(),
            modal: true,
            detach_links,
            added,
        });
        self.forget_layout();

        redraw()
    }

    fn start_transform(&mut self, kind: CanvasTransformKind) -> RegionReply {
        let Some(bounds) = self.snapshot.bounds(true) else { return RegionReply::default() };

        let view = self.node_view();
        let centre_tree = [bounds.left + 0.5 * bounds.width, bounds.top - 0.5 * bounds.height];
        let centre = view.region_point(centre_tree[0], centre_tree[1]);
        let pointer = self.pointer_or_centre();

        self.gesture = Some(CanvasGesture::Transforming { kind, start: pointer, centre, centre_tree, pointer });
        self.forget_layout();

        redraw()
    }

    fn start_lazy_connect(&mut self, kind: LazyConnectKind) -> RegionReply {
        let pointer = self.pointer_or_centre();
        let view = self.node_view();
        let tree_pointer = view.tree_point(pointer);
        let from_node = match locate_canvas_spot(&self.snapshot, tree_pointer, view.zoom) {
            CanvasSpot::Body { node } | CanvasSpot::Header { node } | CanvasSpot::Socket { node, .. } => Some(node),
            _ => self.snapshot.active_node().map(|node| node.identifier),
        };
        let Some(from_node) = from_node else { return RegionReply::default() };
        let Some(drawn) = self.snapshot.node(from_node) else { return RegionReply::default() };

        let origin = [drawn.rect.left + drawn.rect.width * 0.5, drawn.rect.top - drawn.rect.height * 0.5];

        self.gesture = Some(CanvasGesture::LazyConnecting { kind, from_node, origin, pointer });
        self.forget_layout();

        redraw()
    }

    fn start_changing_factor(&mut self) -> RegionReply {
        if !self.snapshot.nodes.iter().any(|node| node.selected) {
            return RegionReply::default();
        }

        let pointer = self.pointer_or_centre();

        self.gesture = Some(CanvasGesture::ChangingFactor { start_x: pointer.x, factor: 0.0 });
        self.forget_layout();

        redraw()
    }

    fn start_backdrop_move(&mut self) {
        if self.backdrop_placement().is_none() {
            return;
        }

        self.gesture = Some(CanvasGesture::MovingBackdrop {
            last: None,
            original_offset: self.options.backdrop_offset,
            modal: true,
        });
        self.forget_layout();
    }

    fn fit_backdrop(&mut self) {
        let Some(backdrop) = self.snapshot.backdrop.filter(|_| self.shows_backdrop()) else { return };

        self.options.backdrop_zoom = fitted_backdrop_zoom(&backdrop, self.geometry().canvas, self.pixels_per_point);
        self.options.backdrop_offset = [0.0, 0.0];
        self.forget_layout();
    }

    fn zoom_backdrop(&mut self, factor: f32) -> RegionReply {
        self.options.backdrop_zoom = (self.options.backdrop_zoom * factor).max(0.01);
        self.forget_layout();

        redraw()
    }

    fn frame(&mut self, bounds: Option<TreeRect>) -> RegionReply {
        let Some(bounds) = bounds else { return RegionReply::default() };

        self.store_view(NodeView::framing(bounds, self.geometry().canvas));

        redraw()
    }

    fn reset_backdrop(&mut self) -> RegionReply {
        self.move_backdrop(1.0, [0.0, 0.0]);

        redraw()
    }

    fn zoom_view(&mut self, factor: f32) -> RegionReply {
        let canvas = self.geometry().canvas;
        let mut view = self.node_view();

        view.zoom_by(factor, RegionPoint { x: canvas.x + 0.5 * canvas.width, y: canvas.y + 0.5 * canvas.height });
        self.store_view(view);

        redraw()
    }

    fn arm_one_shot(&mut self, kind: SweepKind, mode: SelectMode) -> RegionReply {
        self.one_shot = Some((kind, mode));

        RegionReply::default()
    }

    fn paste_location(&self) -> [f32; 2] {
        self.node_view().tree_point(self.pointer_or_centre())
    }

    fn duplicate_and_move(&mut self, linked: bool, keep_inputs: bool) -> RegionReply {
        let mut reply = running(vec![NodeEditorOperator::Duplicate { linked, keep_inputs }]);

        reply.commands.extend(self.start_modal_move().commands);

        reply
    }

    fn node_under_pointer(&self) -> Option<&DrawnNode> {
        let point = self.pointer.filter(|point| self.geometry().canvas.contains(*point))?;
        let tree_point = self.node_view().tree_point(point);

        self.snapshot.nodes.iter().rev().find(|node| node.rect.contains(tree_point[0], tree_point[1]))
    }

    fn frame_under_pointer(&self) -> Option<i32> {
        let point = self.pointer.filter(|point| self.geometry().canvas.contains(*point))?;
        let tree_point = self.node_view().tree_point(point);

        self.snapshot
            .nodes
            .iter()
            .filter(|node| node.shape == NodeShape::Frame && node.rect.contains(tree_point[0], tree_point[1]))
            .min_by(|one, other| {
                let area = one.rect.width * one.rect.height;
                let other_area = other.rect.width * other.rect.height;

                area.total_cmp(&other_area)
            })
            .map(|frame| frame.identifier)
    }

    fn enter_or_exit_group_under_pointer(&mut self) -> RegionReply {
        let entering = self.node_under_pointer().and_then(|node| {
            (node.shape != NodeShape::Frame).then_some(())?;

            node.group.map(|group| (group, node.identifier))
        });

        match entering {
            Some((group, node)) => running(vec![NodeEditorOperator::EnterGroup { group, node }]),
            None if self.snapshot.header.inside_group => running(vec![NodeEditorOperator::ExitGroup]),
            None => RegionReply::default(),
        }
    }

    fn attach_to_frame_under_pointer(&mut self) -> RegionReply {
        match self.frame_under_pointer() {
            Some(frame) => running(vec![NodeEditorOperator::AttachToFrame { frame }]),
            None => RegionReply::default(),
        }
    }

    fn select_and_link_viewer(&mut self) -> RegionReply {
        let Some(node) = self.node_under_pointer().map(|node| node.identifier) else {
            return RegionReply::default();
        };

        running(vec![
            NodeEditorOperator::ClearViewer,
            NodeEditorOperator::FindNode { node },
            NodeEditorOperator::LinkViewer { node },
        ])
    }

    fn edit_group(&mut self) -> RegionReply {
        let entering = self
            .snapshot
            .active_node()
            .filter(|node| node.selected)
            .and_then(|node| node.group.map(|group| (group, node.identifier)));

        match entering {
            Some((group, node)) => running(vec![NodeEditorOperator::EnterGroup { group, node }]),
            None if self.snapshot.header.inside_group => running(vec![NodeEditorOperator::ExitGroup]),
            None => RegionReply::default(),
        }
    }

    pub fn drop_group_asset(&mut self, asset: &str, point: RegionPoint) -> RegionReply {
        if !self.geometry().canvas.contains(point) || self.snapshot.tree.is_none() {
            return RegionReply::default();
        }

        let location = self.node_view().tree_point(point);

        running(vec![NodeEditorOperator::AddGroupAsset { asset: asset.to_owned(), location }])
    }

    fn find_node(&mut self, node: i32) -> RegionReply {
        let bounds = self.snapshot.node(node).map(|found| found.rect);
        let mut reply = running(vec![NodeEditorOperator::FindNode { node }]);

        reply.commands.extend(self.frame(bounds).commands);

        reply
    }

    fn frame_nodes(&mut self, only_selected: bool) -> Option<RegionReply> {
        let bounds = self.snapshot.bounds(only_selected)?;
        let shown = self.node_view();

        if self.snapshot.lone_node(only_selected).is_some() && shown.shows_more_than(&bounds) {
            self.store_view(shown.centred_on(&bounds));

            return Some(redraw());
        }

        Some(self.frame(Some(bounds)))
    }

    pub fn navigate_node_view(&mut self, navigation: NodeViewNavigation) -> Option<RegionReply> {
        let wheel = 2.0 * WHEEL_ZOOM_STEP;

        match navigation {
            NodeViewNavigation::FrameAll => self.frame_nodes(false),
            NodeViewNavigation::FrameSelected => self.frame_nodes(true),
            NodeViewNavigation::ZoomIn => Some(self.zoom_view(1.0 / (1.0 - wheel))),
            NodeViewNavigation::ZoomOut => Some(self.zoom_view(1.0 - wheel)),
            NodeViewNavigation::MoveBackdrop => {
                self.backdrop_placement()?;
                self.start_backdrop_move();

                Some(redraw())
            }
            NodeViewNavigation::ZoomBackdrop { factor } => Some(self.zoom_backdrop(factor)),
            NodeViewNavigation::FitBackdrop => {
                self.snapshot.backdrop.filter(|_| self.shows_backdrop())?;
                self.fit_backdrop();

                Some(redraw())
            }
            NodeViewNavigation::EditGroup => Some(self.edit_group()),
        }
    }

    fn navigated(&mut self, navigation: NodeViewNavigation) -> RegionReply {
        self.navigate_node_view(navigation).unwrap_or_default()
    }

    pub fn perform_operator(&mut self, id: &str) -> RegionReply {
        if let Some(found) = words_after(id, &["node", "find_node"], '.').and_then(|word| word.parse().ok()) {
            return self.find_node(found);
        }
        if let Some(rest) = words_after(id, &["node", "select_grouped"], '.') {
            let (key, extend) = words_before(rest, &["extend"], '.').map_or((rest, false), |key| (key, true));
            return running(vec![NodeEditorOperator::SelectGrouped { by: key.to_uppercase(), extend }]);
        }

        if let Some(NodeEditorViewOperation::ResetBackdrop) = NodeEditorViewOperation::parse(id) {
            return self.reset_backdrop();
        }

        match id {
            "node.select_all.select" => {
                running(vec![NodeEditorOperator::SelectAll { action: SelectAllAction::Select }])
            }
            "node.select_all.deselect" => {
                running(vec![NodeEditorOperator::SelectAll { action: SelectAllAction::Deselect }])
            }
            "node.select_all.invert" => {
                running(vec![NodeEditorOperator::SelectAll { action: SelectAllAction::Invert }])
            }
            "node.select_box" => self.arm_one_shot(SweepKind::Box, SelectMode::Set),
            "node.select_circle" => self.arm_one_shot(SweepKind::Circle, SelectMode::Extend),
            "node.select_lasso" => self.arm_one_shot(SweepKind::Lasso, SelectMode::Set),
            "node.select_lasso.add" => self.arm_one_shot(SweepKind::Lasso, SelectMode::Extend),
            "node.select_lasso.sub" => self.arm_one_shot(SweepKind::Lasso, SelectMode::Subtract),
            "node.select_linked_from" => running(vec![NodeEditorOperator::SelectLinked { to: false }]),
            "node.select_linked_to" => running(vec![NodeEditorOperator::SelectLinked { to: true }]),
            "node.select_same_type_step" => running(vec![NodeEditorOperator::SelectSameType { next: true }]),
            "node.select_same_type_step.prev" => running(vec![NodeEditorOperator::SelectSameType { next: false }]),
            "node.select.clear_viewer" => running(vec![NodeEditorOperator::ClearViewer]),
            "node.link_viewer" => match self.snapshot.active_node() {
                Some(active) => running(vec![NodeEditorOperator::LinkViewer { node: active.identifier }]),
                None => RegionReply::default(),
            },
            "transform.translate.view2d_edge_pan" | "node.translate_attach" => self.start_modal_move(),
            "transform.rotate" => self.start_transform(CanvasTransformKind::Rotate),
            "transform.resize" => self.start_transform(CanvasTransformKind::Scale),
            "node.clipboard_paste" => running(vec![NodeEditorOperator::Paste { location: self.paste_location() }]),
            "node.duplicate_move" => self.duplicate_and_move(false, false),
            "node.duplicate_move_linked" => self.duplicate_and_move(true, false),
            "node.duplicate_move_keep_inputs" => self.duplicate_and_move(false, true),
            "node.link_make.replace" => running(vec![NodeEditorOperator::MakeLinks { replace: true }]),
            "node.links_cut" => self.arm_one_shot(SweepKind::Path(PathTool::CutLinks), SelectMode::Set),
            "node.links_mute" => self.arm_one_shot(SweepKind::Path(PathTool::MuteLinks), SelectMode::Set),
            "node.add_reroute" => self.arm_one_shot(SweepKind::Path(PathTool::AddReroute), SelectMode::Set),
            "node.group_edit" => self.navigated(NodeViewNavigation::EditGroup),
            "node.group_enter_exit" => self.enter_or_exit_group_under_pointer(),
            "node.nw_lazy_connect" => self.start_lazy_connect(LazyConnectKind::Connect),
            "node.nw_lazy_mix" => self.start_lazy_connect(LazyConnectKind::Mix),
            "node.nw_factor" => self.start_changing_factor(),
            _ if wrangles_nodes(id) => running(vec![NodeEditorOperator::WrangleNodes { row: id.to_owned() }]),
            _ if id.starts_with(VIEWER_SHORTCUT_SET) => match id[VIEWER_SHORTCUT_SET.len()..].parse() {
                Ok(index) => running(vec![NodeEditorOperator::SetViewerShortcut { index }]),
                Err(_) => RegionReply::default(),
            },
            _ if id.starts_with(VIEWER_SHORTCUT_GET) => match id[VIEWER_SHORTCUT_GET.len()..].parse() {
                Ok(index) => running(vec![NodeEditorOperator::UseViewerShortcut { index }]),
                Err(_) => RegionReply::default(),
            },
            "node.attach" => self.attach_to_frame_under_pointer(),
            "node.select_link_viewer" => self.select_and_link_viewer(),
            "node.move_detach_links" | "node.move_detach_links_release" => self.start_move(true, false),
            "node.detach_translate_attach" => {
                let mut reply = running(vec![NodeEditorOperator::Detach]);

                reply.commands.extend(self.start_modal_move().commands);

                reply
            }
            "node.translate_attach_remove_on_cancel" => self.start_move(false, true),
            "node.group_edit.exit" => running(vec![NodeEditorOperator::ExitGroup]),
            "node.group_separate.copy" => running(vec![NodeEditorOperator::SeparateFromGroup { copy: true }]),
            "node.group_separate.move" => running(vec![NodeEditorOperator::SeparateFromGroup { copy: false }]),
            "node.backimage_move" => self.navigated(NodeViewNavigation::MoveBackdrop),
            "node.backimage_zoom" => self.navigated(NodeViewNavigation::ZoomBackdrop { factor: BACKDROP_ZOOM_STEP }),
            "node.backimage_zoom.factor_0.8333333" => {
                self.navigated(NodeViewNavigation::ZoomBackdrop { factor: 1.0 / BACKDROP_ZOOM_STEP })
            }
            "node.backimage_fit" => self.navigated(NodeViewNavigation::FitBackdrop),
            "property.use_snap_node" => {
                self.options.snaps = !self.options.snaps;
                self.forget_layout();

                redraw()
            }
            "node.view_all" => self.navigated(NodeViewNavigation::FrameAll),
            "node.view_selected" => self.navigated(NodeViewNavigation::FrameSelected),
            "view2d.zoom_in" => self.navigated(NodeViewNavigation::ZoomIn),
            "view2d.zoom_out" => self.navigated(NodeViewNavigation::ZoomOut),
            "wm.tool_set_by_id.cycle.builtin.select_box" => {
                self.options.tool = self.options.tool.next_select_tool();
                self.forget_layout();

                redraw()
            }
            _ => match NodeEditorOperator::parse(id) {
                Some(operator) => running(vec![operator]),
                None => RegionReply::default(),
            },
        }
    }

    fn modal_key(&mut self, key: &str, modifiers: KeyModifiers) -> Option<RegionReply> {
        let gesture = self.gesture.as_ref()?;
        if key == "t" && matches!(gesture, CanvasGesture::Moving { .. }) {
            self.options.insert_offset_rightwards = !self.options.insert_offset_rightwards;
            return Some(RegionReply::default());
        }
        if let CanvasGesture::Annotating(_) = gesture {
            return Some(self.pressed_annotation_key(key, modifiers));
        }
        if key == "escape" {
            return Some(self.cancel_gesture());
        }

        (Self::is_modal(gesture) && matches!(key, "return" | "enter")).then(|| self.confirm_modal(modifiers))
    }

    fn operator_for_key(&self, key: &str, modifiers: KeyModifiers) -> Option<NodeEditorOperator> {
        let ctrl = command_held(modifiers);
        let (alt, shift) = (modifiers.option, modifiers.shift);

        let operator = match key {
            "a" if alt => NodeEditorOperator::SelectAll { action: SelectAllAction::Deselect },
            "a" if !ctrl && !shift => NodeEditorOperator::SelectAll { action: SelectAllAction::Select },
            "i" if ctrl => NodeEditorOperator::SelectAll { action: SelectAllAction::Invert },
            "x" if ctrl => NodeEditorOperator::DeleteReconnect,
            "x" | "delete" | "forward_delete" => NodeEditorOperator::Delete,
            "c" if ctrl => NodeEditorOperator::CopyNodes,
            "v" if ctrl => NodeEditorOperator::Paste { location: self.paste_location() },
            "j" if ctrl => NodeEditorOperator::Join,
            "f" if shift => NodeEditorOperator::MakeLinks { replace: true },
            "f" if !ctrl => NodeEditorOperator::MakeLinks { replace: false },
            "p" if alt => NodeEditorOperator::Detach,
            "p" if ctrl => NodeEditorOperator::ParentSet,
            "g" if ctrl && alt => NodeEditorOperator::Ungroup,
            "g" if ctrl => NodeEditorOperator::MakeGroup,
            "h" if ctrl => NodeEditorOperator::HideSocketToggle,
            "h" if shift => NodeEditorOperator::PreviewToggle,
            "h" => NodeEditorOperator::CollapseSelected,
            "m" => NodeEditorOperator::MuteToggle,
            "l" if shift => NodeEditorOperator::SelectLinked { to: false },
            "l" => NodeEditorOperator::SelectLinked { to: true },
            "[" => NodeEditorOperator::SelectSameType { next: false },
            "]" => NodeEditorOperator::SelectSameType { next: true },
            "g" if shift => NodeEditorOperator::OpenMenu { menu: "NODE_MT_select_grouped".to_owned() },
            "f" if ctrl => NodeEditorOperator::OpenMenu { menu: "NODE_MT_find_node".to_owned() },
            "a" if shift => NodeEditorOperator::OpenMenu { menu: "NODE_MT_add".to_owned() },
            _ => return None,
        };

        Some(operator)
    }

    pub fn press_key(&mut self, key: &str, modifiers: KeyModifiers, geometry: &NodeEditorGeometry) -> RegionReply {
        if let Some(reply) = self.modal_key(key, modifiers) {
            return reply;
        }
        if let Some(operator) = self.operator_for_key(key, modifiers) {
            if let NodeEditorOperator::OpenMenu { menu } = &operator {
                return menu_opened_at(menu, self.pointer_or_centre());
            }

            return running(vec![operator]);
        }

        let ctrl = command_held(modifiers);
        let backdrop_shown = self.backdrop_placement().is_some();

        match key {
            "g" => self.start_modal_move(),
            "r" => self.start_transform(CanvasTransformKind::Rotate),
            "s" => self.start_transform(CanvasTransformKind::Scale),
            "d" if modifiers.shift => self.duplicate_and_move(false, false),
            "d" if modifiers.option => self.duplicate_and_move(true, false),
            "tab" if ctrl => running(vec![NodeEditorOperator::ExitGroup]),
            "tab" if !modifiers.shift && !modifiers.option => self.edit_group(),
            "b" => self.arm_one_shot(SweepKind::Box, SelectMode::Set),
            "c" => self.arm_one_shot(SweepKind::Circle, SelectMode::Extend),
            "n" => {
                self.set_shows_sidebar(!self.shows_sidebar);
                redraw()
            }
            "home" if modifiers.option && backdrop_shown => {
                self.fit_backdrop();
                redraw()
            }
            "home" => self.frame(self.snapshot.bounds(false)),
            "." => self.frame(self.snapshot.bounds(true)),
            "v" if backdrop_shown && modifiers.option => self.zoom_backdrop(BACKDROP_ZOOM_STEP),
            "v" if backdrop_shown => self.zoom_backdrop(1.0 / BACKDROP_ZOOM_STEP),
            "=" | "+" if geometry.canvas.width > 0.0 => self.zoom_view(KEY_ZOOM_FACTOR),
            "-" if geometry.canvas.width > 0.0 => self.zoom_view(1.0 / KEY_ZOOM_FACTOR),
            _ => RegionReply::default(),
        }
    }
}

fn wrangles_nodes(id: &str) -> bool {
    words_after(id, &["node"], '.')
        .is_some_and(|operator| leads_with(operator, &["nw"], '_') || leads_with(operator, &["lazy", "connect"], '_'))
}
