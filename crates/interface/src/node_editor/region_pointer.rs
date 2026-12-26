use crate::hit_path::hit_list::HitAction;
use crate::hit_path::menu_choice::MenuChoice;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::hit_lookup::find_enabled_target_at;
use crate::panel_column_drag::{PanelColumnDrag, PanelDragAnswer};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_screen_values::node_editor_tools::NodeTool;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::node_editor::canvas_extras::BACKDROP_FIT_PADDING_POINTS;
use crate::node_editor::canvas_gesture::{
    CanvasGesture, DragStart, SweepKind, begin_drag, circle_operator, click_operator, double_click_operator,
    finish_link, lazy_connect_operator, move_gesture, pending_has_travelled, select_mode_held, sweep_of_tool,
    sweep_operator, transform_operator,
};
use crate::node_editor::canvas_hit_test::{CanvasSpot, locate_canvas_spot};
use crate::node_editor::node_editor_geometry::NodeEditorGeometry;
use crate::node_editor::node_editor_region::{NodeEditorRegion, menu_opened_at, run_operators};
use crate::node_editor::node_editor_snapshot::NodeShape;
use crate::operations::node_editor_operator::{
    GizmoDrag, InsertRequest, NodeEditorOperator, NodeEditorViewOperation, PathTool, ViewOptionsEntry,
};
use crate::region::annotation_canvas::moved_annotation;
use melyth_connection_values::node_select_mode::SelectMode;

pub const CONTEXT_MENU: &str = "NODE_MT_context_menu";
const GIZMO_GESTURE_BASE: u64 = 1 << 53;
const WHEEL_ZOOM_FACTOR: f32 = 0.01;

fn command_held(modifiers: KeyModifiers) -> bool {
    modifiers.command || modifiers.control
}

impl NodeEditorRegion {
    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        if let Some(reply) = self.drag_sidebar_panel(event) {
            return reply;
        }

        let geometry = self.geometry();
        let busy_widget = {
            let states = self.behaviour.states();
            states.editing.widget.is_some() || states.dragging.is_some()
        };

        match event {
            RegionEvent::Resized { width_points, height_points, pixels_per_point } => {
                self.region_view.width_points = *width_points;
                self.region_view.height_points = *height_points;
                self.pixels_per_point = pixels_per_point.max(1.0);
                self.forget_layout();

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            RegionEvent::PointerPressed { point, button, modifiers, clicks } if !busy_widget => {
                self.press(*point, *button, *modifiers, *clicks, &geometry, event)
            }
            RegionEvent::PointerMoved { point, modifiers } => {
                self.pointer = Some(*point);
                if self.gesture.is_some() {
                    return self.move_pointer(*point, *modifiers);
                }

                self.note_canvas_tooltip(*point, &geometry);

                let mut reply = self.respond_with_widgets(event);

                if self.options.tool == NodeTool::SelectCircle {
                    self.forget_layout();
                    reply.redraw = true;
                }

                reply
            }
            RegionEvent::PointerReleased { point, modifiers, .. }
                if self.gesture.as_ref().is_some_and(|gesture| !Self::is_modal(gesture)) =>
            {
                self.release(*point, *modifiers)
            }
            RegionEvent::PointerLeft => {
                self.pointer = None;
                self.respond_with_widgets(event)
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => {
                self.scroll(*point, [*delta_x_points, *delta_y_points], KeyModifiers::default(), &geometry)
            }
            RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers } => {
                self.scroll(*point, [*delta_x_points, *delta_y_points], *modifiers, &geometry)
            }
            RegionEvent::Magnified { point, scale_delta } if geometry.canvas.contains(*point) => {
                let mut view = self.node_view();

                view.zoom_by(1.0 + scale_delta, *point);
                self.store_view(view);

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            RegionEvent::KeyPressed { key, modifiers } if !busy_widget => self.press_key(key, *modifiers, &geometry),
            RegionEvent::MenuChosen {
                choice:
                    MenuChoice::Region(PressedOperation::NodeEditorView(NodeEditorViewOperation::ChooseViewOption {
                        entry,
                        ..
                    })),
                ..
            } => {
                self.choose_view_entry(*entry);

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            _ => self.respond_with_widgets(event),
        }
    }

    fn choose_view_entry(&mut self, entry: ViewOptionsEntry) {
        match entry {
            ViewOptionsEntry::PreviewShape { flat } => self.options.previews_are_flat = flat,
            ViewOptionsEntry::Toggle(option) => {
                let flag = !self.view_flag(option);

                self.set_view_value(option, &ShownValue::Flag(flag));
            }
        }

        self.forget_layout();
    }

    pub fn is_modal(gesture: &CanvasGesture) -> bool {
        matches!(
            gesture,
            CanvasGesture::Moving { modal: true, .. }
                | CanvasGesture::Transforming { .. }
                | CanvasGesture::MovingBackdrop { modal: true, .. }
                | CanvasGesture::LazyConnecting { .. }
                | CanvasGesture::ChangingFactor { .. }
        ) || matches!(gesture, CanvasGesture::Annotating(annotation) if annotation.is_polygon())
    }

    fn colour_picker(&self, point: RegionPoint) -> Option<RegionCommand> {
        let target = find_enabled_target_at(&self.laid_out.hits, point)?;
        let HitAction::SetProperty { control: PropertyControl::Colour { .. }, current, .. } = &target.action else {
            return None;
        };

        let component = |index: usize| match current {
            ShownValue::Reals(numbers) => numbers.get(index).copied().unwrap_or(1.0) as f32,
            _ => 1.0,
        };

        Some(RegionCommand::OpenColourPicker {
            control_id: target.control_id.clone(),
            colour: Rgba::new(component(0), component(1), component(2), component(3)),
            has_alpha: target.picks_alpha(),
            below: target.rect,
        })
    }

    fn press(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        modifiers: KeyModifiers,
        clicks: u8,
        geometry: &NodeEditorGeometry,
        event: &RegionEvent,
    ) -> RegionReply {
        self.pointer = Some(point);
        if self.pressed_open_annotation(point, button, modifiers) {
            return RegionReply { redraw: true, ..RegionReply::default() };
        }
        if self.gesture.as_ref().is_some_and(Self::is_modal) {
            return if button == LogicalPointerButton::Primary {
                self.confirm_modal(modifiers)
            } else {
                self.cancel_gesture()
            };
        }
        if let Some(picker) = self.colour_picker(point) {
            return RegionReply { redraw: true, commands: vec![picker], ..RegionReply::default() };
        }

        let on_widget = find_enabled_target_at(&self.laid_out.hits, point).is_some();
        if on_widget || !geometry.canvas.contains(point) {
            return self.respond_with_widgets(event);
        }

        match button {
            LogicalPointerButton::Middle => self.press_middle(point, modifiers),
            LogicalPointerButton::Secondary => self.press_secondary(point, modifiers),
            LogicalPointerButton::Primary => self.press_primary(point, modifiers, clicks),
            LogicalPointerButton::Back | LogicalPointerButton::Forward => RegionReply::default(),
        }
    }

    fn press_middle(&mut self, point: RegionPoint, modifiers: KeyModifiers) -> RegionReply {
        self.gesture = Some(if modifiers.option && self.backdrop_placement().is_some() {
            CanvasGesture::MovingBackdrop {
                last: Some(point),
                original_offset: self.options.backdrop_offset,
                modal: false,
            }
        } else if command_held(modifiers) {
            CanvasGesture::Zooming { last: point, anchor: point }
        } else {
            CanvasGesture::Panning { last: point }
        });

        RegionReply::default()
    }

    fn press_secondary(&mut self, point: RegionPoint, modifiers: KeyModifiers) -> RegionReply {
        let path = if command_held(modifiers) {
            Some(if modifiers.option { PathTool::MuteLinks } else { PathTool::CutLinks })
        } else if modifiers.shift {
            Some(PathTool::AddReroute)
        } else {
            None
        };
        if path.is_some() && self.snapshot.tree.is_none() {
            return RegionReply::default();
        }
        if let Some(tool) = path {
            self.gesture = Some(CanvasGesture::Sweeping {
                kind: SweepKind::Path(tool),
                mode: SelectMode::Set,
                start: point,
                points: vec![point],
            });
            return RegionReply::default();
        }
        if modifiers.option && self.backdrop_placement().is_some() {
            self.gesture = Some(CanvasGesture::SamplingBackdrop);
            return self.sample_backdrop(point);
        }

        menu_opened_at(CONTEXT_MENU, point)
    }

    fn press_primary(&mut self, point: RegionPoint, modifiers: KeyModifiers, clicks: u8) -> RegionReply {
        if self.snapshot.tree.is_none() {
            return RegionReply::default();
        }
        if self.shows_gizmo()
            && let (Some(placement), Some(gizmo)) = (self.backdrop_placement(), self.snapshot.gizmo.as_ref())
        {
            let pixel = placement.pixel(point);
            if let Some(handle) = gizmo.find_handle_at(pixel) {
                let (node, handle) = (gizmo.node, handle.to_owned());
                let gesture = self.next_gesture(GIZMO_GESTURE_BASE);

                self.gesture = Some(CanvasGesture::DraggingGizmo { node, handle, start_pixel: pixel, gesture });
                self.forget_layout();

                return RegionReply { redraw: true, ..RegionReply::default() };
            }
        }

        if self.one_shot.is_none() && self.began_annotation(point, modifiers) {
            return RegionReply { redraw: true, ..RegionReply::default() };
        }

        let path_sweep = if matches!(self.one_shot, Some((SweepKind::Path(_), _))) {
            self.one_shot.take()
        } else if self.one_shot.is_none()
            && matches!(self.options.tool, NodeTool::LinksCut | NodeTool::LinksMute | NodeTool::AddReroute)
        {
            sweep_of_tool(self.options.tool, modifiers)
        } else {
            None
        };
        if let Some((kind, mode)) = path_sweep {
            self.gesture = Some(CanvasGesture::Sweeping { kind, mode, start: point, points: vec![point] });

            return RegionReply::default();
        }

        let lasso_held = modifiers.option && command_held(modifiers);
        if self.options.tool == NodeTool::SelectCircle && self.one_shot.is_none() && !lasso_held {
            let mode = select_mode_held(modifiers);
            let stroke_mode = if mode == SelectMode::Set { SelectMode::Extend } else { mode };
            let view = self.node_view();
            let mut reply = RegionReply { redraw: true, ..RegionReply::default() };

            self.gesture = Some(CanvasGesture::Sweeping {
                kind: SweepKind::Circle,
                mode: stroke_mode,
                start: point,
                points: vec![point],
            });
            self.forget_layout();
            run_operators(&mut reply, vec![circle_operator(point, mode, &view)]);

            return reply;
        }

        let view = self.node_view();
        let spot = locate_canvas_spot(&self.snapshot, view.tree_point(point), view.zoom);
        if clicks >= 2 {
            let mut reply = RegionReply::default();

            if let Some(operator) = double_click_operator(&self.snapshot, &spot) {
                run_operators(&mut reply, vec![operator]);
            }

            return reply;
        }

        self.gesture = Some(CanvasGesture::Pending { start: point, spot, modifiers });

        RegionReply::default()
    }

    fn sweep_for(&self, spot: &CanvasSpot, modifiers: KeyModifiers) -> Option<(SweepKind, SelectMode)> {
        if self.one_shot.is_some() {
            return self.one_shot;
        }

        let lasso_held = modifiers.option && command_held(modifiers);

        (*spot == CanvasSpot::Empty && !lasso_held).then(|| sweep_of_tool(self.options.tool, modifiers)).flatten()
    }

    fn move_pointer(&mut self, point: RegionPoint, modifiers: KeyModifiers) -> RegionReply {
        let mut reply = RegionReply::default();
        let Some(mut gesture) = self.gesture.take() else { return reply };

        if pending_has_travelled(&gesture, point)
            && let CanvasGesture::Pending { start, spot, modifiers: held } = &gesture
        {
            let mut operators = Vec::new();
            let drag = DragStart {
                snapshot: &self.snapshot,
                start: *start,
                spot,
                modifiers: *held,
                pointer: point,
                sweep: self.sweep_for(spot, *held),
            };
            let started = begin_drag(&drag, &mut operators);

            self.one_shot = None;
            if !operators.is_empty() {
                run_operators(&mut reply, operators);
            }

            match started {
                Some(started) => gesture = started,
                None => return reply,
            }
        }

        let view_before = self.node_view();
        let mut view = view_before;

        match &mut gesture {
            CanvasGesture::MovingBackdrop { last, .. } => {
                if let Some(previous) = *last {
                    self.shift_backdrop([point.x - previous.x, point.y - previous.y]);
                }

                *last = Some(point);
            }
            CanvasGesture::DraggingGizmo { node, handle, start_pixel, gesture: drag_gesture } => {
                if let Some(placement) = self.backdrop_placement() {
                    let drag = GizmoDrag {
                        node: *node,
                        handle: handle.clone(),
                        start: *start_pixel,
                        end: placement.pixel(point),
                        shift_held: modifiers.shift,
                        backdrop_zoom: self.options.backdrop_zoom,
                        backdrop_offset: self.options.backdrop_offset,
                        gesture: *drag_gesture,
                    };
                    run_operators(&mut reply, vec![NodeEditorOperator::DragGizmo(drag)]);
                }
            }
            CanvasGesture::SamplingBackdrop => {
                reply.commands.extend(self.sample_backdrop(point).commands);
            }
            CanvasGesture::Annotating(annotation) => moved_annotation(annotation, point, modifiers),
            other => move_gesture(other, point, &mut view),
        }

        if let CanvasGesture::Sweeping { kind: SweepKind::Circle, mode, .. } = &gesture {
            run_operators(&mut reply, vec![circle_operator(point, *mode, &view)]);
        }

        let shows_change = !matches!(gesture, CanvasGesture::Pending { .. });

        self.gesture = Some(gesture);
        if view != view_before {
            self.store_view(view);
        }
        if shows_change {
            self.forget_layout();
            reply.redraw = true;
        }

        reply
    }

    fn visible_tree_rect(&self) -> [f32; 4] {
        let view = self.node_view();
        let canvas = view.canvas;
        let corner = view.tree_point(RegionPoint { x: canvas.x, y: canvas.y });
        let opposite = view.tree_point(RegionPoint { x: canvas.max_x(), y: canvas.max_y() });

        [corner[0].min(opposite[0]), corner[1].min(opposite[1]), corner[0].max(opposite[0]), corner[1].max(opposite[1])]
    }

    fn finish_move(&self, offset: [f32; 2], detach_links: bool, modifiers: KeyModifiers) -> Option<NodeEditorOperator> {
        let shown = self.shown_snapshot();
        let inserts = shown.as_ref().and_then(|shown| self.insert_link(shown)).is_some();
        if offset == [0.0, 0.0] && !inserts {
            return None;
        }

        let insert = inserts.then(|| InsertRequest {
            view: self.visible_tree_rect(),
            attaches: !modifiers.option,
            rightwards: self.options.insert_offset_rightwards,
        });

        Some(NodeEditorOperator::Translate { offset, snap: self.options.snaps, detach_links, insert })
    }

    fn release(&mut self, point: RegionPoint, modifiers: KeyModifiers) -> RegionReply {
        let mut reply = RegionReply { redraw: true, ..RegionReply::default() };
        let view = self.node_view();
        let operator = match self.gesture.as_ref() {
            Some(CanvasGesture::Pending { spot, modifiers: held, .. }) => Some(click_operator(spot, *held)),
            Some(CanvasGesture::Moving { offset, detach_links, .. }) => {
                self.finish_move(*offset, *detach_links, modifiers)
            }
            Some(CanvasGesture::Resizing { node, start_width, width, .. }) if width != start_width => {
                Some(NodeEditorOperator::Resize { node: *node, width: *width })
            }
            Some(gesture @ CanvasGesture::Linking { .. }) => finish_link(&self.snapshot, &view, gesture, point),
            Some(gesture @ CanvasGesture::Sweeping { .. }) => sweep_operator(gesture, &view),
            Some(CanvasGesture::Annotating(annotation)) => self.annotation_operator(annotation),
            _ => None,
        };

        if matches!(self.gesture, Some(CanvasGesture::SamplingBackdrop)) {
            self.backdrop_readout = None;
        }

        self.gesture = None;
        self.forget_layout();
        if let Some(operator) = operator {
            run_operators(&mut reply, vec![operator]);
        }

        reply
    }

    pub fn confirm_modal(&mut self, modifiers: KeyModifiers) -> RegionReply {
        let mut reply = RegionReply { redraw: true, ..RegionReply::default() };
        let operator = match self.gesture.as_ref() {
            Some(CanvasGesture::Moving { offset, detach_links, .. }) => {
                self.finish_move(*offset, *detach_links, modifiers)
            }
            Some(gesture @ CanvasGesture::Transforming { .. }) => transform_operator(gesture),
            Some(gesture @ CanvasGesture::LazyConnecting { .. }) => {
                let view = self.node_view();

                lazy_connect_operator(&self.snapshot, &view, gesture)
            }
            Some(CanvasGesture::ChangingFactor { factor, .. }) => {
                Some(NodeEditorOperator::ChangeMixFactor { factor: *factor })
            }
            Some(CanvasGesture::Annotating(annotation)) => self.annotation_operator(annotation),
            _ => None,
        };

        self.gesture = None;
        self.forget_layout();
        if let Some(operator) = operator {
            run_operators(&mut reply, vec![operator]);
        }

        reply
    }

    pub fn cancel_gesture(&mut self) -> RegionReply {
        if let Some(CanvasGesture::MovingBackdrop { original_offset, .. }) = self.gesture {
            self.options.backdrop_offset = original_offset;
        }

        let mut reply = RegionReply { redraw: true, ..RegionReply::default() };

        if matches!(self.gesture, Some(CanvasGesture::Moving { added: true, .. })) {
            run_operators(&mut reply, vec![NodeEditorOperator::Delete]);
        }

        self.gesture = None;
        self.backdrop_readout = None;
        self.forget_layout();

        reply
    }

    pub fn shift_backdrop(&mut self, delta_points: [f32; 2]) {
        let Some(placement) = self.backdrop_placement() else { return };

        let scale = self.pixels_per_point.max(1.0);
        let canvas = self.geometry().canvas;
        let zoom = self.options.backdrop_zoom;
        let reach_x = 0.5 * canvas.width * scale + 0.5 * placement.width_pixels * zoom - BACKDROP_FIT_PADDING_POINTS;
        let reach_y = 0.5 * canvas.height * scale + 0.5 * placement.height_pixels * zoom - BACKDROP_FIT_PADDING_POINTS;
        let offset = self.options.backdrop_offset;

        self.options.backdrop_offset = [
            (offset[0] + delta_points[0] * scale).clamp(-reach_x.abs(), reach_x.abs()),
            (offset[1] - delta_points[1] * scale).clamp(-reach_y.abs(), reach_y.abs()),
        ];
        self.forget_layout();
    }

    fn sample_backdrop(&mut self, point: RegionPoint) -> RegionReply {
        let mut reply = RegionReply::default();
        let Some(placement) = self.backdrop_placement() else { return reply };

        let pixel = placement.pixel(point);
        let inside = pixel[0] >= 0.0
            && pixel[1] >= 0.0
            && pixel[0] < placement.width_pixels
            && pixel[1] < placement.height_pixels;
        if !inside {
            self.set_backdrop_readout(None);
            reply.redraw = true;

            return reply;
        }

        run_operators(
            &mut reply,
            vec![NodeEditorOperator::SampleBackdrop { pixel: [pixel[0].floor() as i64, pixel[1].floor() as i64] }],
        );

        reply
    }

    fn scroll(
        &mut self,
        point: RegionPoint,
        delta: [f32; 2],
        modifiers: KeyModifiers,
        geometry: &NodeEditorGeometry,
    ) -> RegionReply {
        if geometry.header.contains(point) {
            if !self.header_scroll.scrolled(delta[0], delta[1]) {
                return RegionReply::default();
            }

            self.forget_layout();

            return RegionReply { redraw: true, ..RegionReply::default() };
        }
        if let Some(sidebar) = geometry.sidebar.filter(|sidebar| sidebar.contains(point)) {
            let furthest = (self.laid_out.content_height_points - sidebar.height).max(0.0);

            self.sidebar_scroll_points =
                (self.sidebar_scroll_points - delta[1]).clamp(0.0, furthest.max(self.sidebar_scroll_points));
            self.forget_layout();

            return RegionReply { redraw: true, ..RegionReply::default() };
        }
        if !geometry.canvas.contains(point) || delta == [0.0, 0.0] {
            return RegionReply::default();
        }

        let mut view = self.node_view();

        if command_held(modifiers) {
            view.zoom_by(1.0 + (delta[1] - delta[0]) * WHEEL_ZOOM_FACTOR, point);
        } else if modifiers.shift {
            view.pan_by(delta[1], 0.0);
        } else {
            view.pan_by(delta[0], delta[1]);
        }

        self.store_view(view);

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    pub fn note_canvas_tooltip(&mut self, point: RegionPoint, geometry: &NodeEditorGeometry) {
        self.canvas_tooltip = None;
        if !geometry.canvas.contains(point) {
            return;
        }

        let view = self.node_view();
        let tree_point = view.tree_point(point);

        self.canvas_tooltip = match locate_canvas_spot(&self.snapshot, tree_point, view.zoom) {
            CanvasSpot::Socket { node, socket, is_input } => self
                .snapshot
                .node(node)
                .and_then(|found| {
                    found
                        .sockets
                        .iter()
                        .find(|candidate| candidate.identifier == socket && candidate.is_input == is_input)
                })
                .map(|found| found.name.clone()),
            _ => self
                .snapshot
                .nodes
                .iter()
                .rev()
                .find(|node| {
                    node.shape != NodeShape::Frame
                        && !node.warnings.is_empty()
                        && node.rect.contains(tree_point[0], tree_point[1])
                })
                .map(|node| node.warnings.join("\n")),
        };
    }
}

impl NodeEditorRegion {
    fn drag_sidebar_panel(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        if !self.shows_sidebar {
            return None;
        }

        let Self { laid_out, panels_drag, .. } = self;
        let answer = panels_drag.respond(event, &laid_out.hits)?;

        if answer == PanelDragAnswer::Moved {
            self.forget_layout();
        }

        Some(RegionReply {
            redraw: answer != PanelDragAnswer::Hovering,
            cursor: PanelColumnDrag::cursor(answer),
            ..RegionReply::default()
        })
    }
}
