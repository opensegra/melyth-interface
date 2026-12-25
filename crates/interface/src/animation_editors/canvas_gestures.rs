use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::hit_lookup::find_enabled_target_at;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::animation_command::{AnimationEditorCommand, DragTarget, StripPick};
use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_editor_paths::{CURSOR_VALUE, FRAME_CURRENT_PATH};
use crate::animation_editors::animation_editors_region::{AnimationEditorsRegion, fitted_values_of};
use crate::animation_editors::animation_popover_kind::AnimationPopover;
use crate::animation_editors::animation_snapshot::FrameRange;
use crate::animation_editors::canvas_axes::{CanvasAxes, ValueRange};
use crate::animation_editors::canvas_gesture::{CanvasGesture, moved_far};
use crate::animation_editors::canvas_picking::CanvasPicker;
use crate::animation_editors::editor_geometry::EditorGeometry;
use crate::popup::hosted_key::HostedPopoverOpening;

const SCRUB_GESTURE_BASE: u64 = 1 << 48;
const LARGEST_FRAME: f32 = 1_048_574.0;
const CHANNEL_VIEW_MARGIN: f32 = 0.1;

pub fn commands_of(commands: Vec<AnimationEditorCommand>) -> RegionReply {
    RegionReply {
        redraw: true,
        commands: commands
            .into_iter()
            .map(|command| RegionCommand::RunOperator { operation: command.into() })
            .collect(),
        ..RegionReply::default()
    }
}

fn sorted_pair(first: f32, second: f32) -> [f32; 2] {
    [first.min(second), first.max(second)]
}

fn menu_at(control_id: &str, point: RegionPoint) -> RegionReply {
    RegionReply {
        redraw: true,
        commands: vec![RegionCommand::OpenMenu {
            control_id: control_id.to_owned(),
            options: Vec::new(),
            below: PointRect::new(point.x, point.y, 1.0, 1.0),
        }],
        ..RegionReply::default()
    }
}

impl AnimationEditorsRegion {
    pub fn respond_inside(&mut self, event: &RegionEvent) -> RegionReply {
        let editing_text = self.behaviour.states().editing.widget.is_some();
        if self.circle.is_some()
            && let Some(reply) = self.respond_in_circle_mode(event)
        {
            return reply;
        }

        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.clamp_channel_scroll();
                self.forget_layout();

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            RegionEvent::PointerMoved { point, modifiers } => {
                self.modifiers = *modifiers;
                self.pointer = Some(*point);
                if self.gesture.is_some() {
                    return self.move_gesture(*point);
                }

                self.respond_with_widgets(event)
            }
            RegionEvent::PointerPressed { point, button, modifiers, clicks } => {
                self.modifiers = *modifiers;
                if editing_text {
                    return self.respond_with_widgets(event);
                }

                self.press_pointer(event, *point, *button, *clicks)
            }
            RegionEvent::PointerReleased { point, .. } if self.gesture.is_some() => self.finish_gesture(*point),
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => {
                self.modifiers = KeyModifiers::default();
                self.scroll(*point, *delta_x_points, *delta_y_points)
            }
            RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers } => {
                self.modifiers = *modifiers;
                self.scroll(*point, *delta_x_points, *delta_y_points)
            }
            RegionEvent::Magnified { point, scale_delta } => self.magnify(*point, *scale_delta),
            RegionEvent::KeyPressed { key, .. } if key == "escape" && self.drag_started() => {
                self.gesture = None;

                commands_of(vec![AnimationEditorCommand::FinishDrag { cancelled: true }])
            }
            RegionEvent::KeyPressed { key, modifiers }
                if !editing_text
                    && matches!(key.as_str(), "0" | "numpad_0")
                    && *modifiers == KeyModifiers::default()
                    && self.editor == AnimationEditorKind::NonlinearAnimation =>
            {
                self.view_current_frame()
            }
            RegionEvent::KeyPressed { key, modifiers }
                if !editing_text
                    && matches!(key.as_str(), "." | "period" | "numpad_period")
                    && *modifiers == KeyModifiers::default()
                    && self.editor == AnimationEditorKind::NonlinearAnimation =>
            {
                self.view_selected_strips()
            }
            RegionEvent::KeyPressed { key, modifiers }
                if !editing_text
                    && key == "f"
                    && *modifiers == KeyModifiers { command: true, ..KeyModifiers::default() } =>
            {
                self.channels_select_filter()
            }
            RegionEvent::KeyPressed { key, modifiers }
                if !editing_text
                    && key == "b"
                    && *modifiers == KeyModifiers { shift: true, ..KeyModifiers::default() } =>
            {
                self.zoom_border_armed = true;

                RegionReply::default()
            }
            RegionEvent::KeyPressed { key, modifiers }
                if !editing_text
                    && key == "c"
                    && *modifiers == KeyModifiers::default()
                    && self.editor != AnimationEditorKind::NonlinearAnimation =>
            {
                self.arm_circle_select()
            }
            RegionEvent::KeyPressed { key, modifiers }
                if !editing_text && key == "home" && *modifiers == KeyModifiers::default() =>
            {
                if self.pointer_is_over_the_sidebar() {
                    self.reset_view()
                } else {
                    self.view_all()
                }

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            _ => self.respond_with_widgets(event),
        }
    }

    fn polls_key_selection(&self) -> bool {
        !self.editor.uses_values() || self.snapshot.shows_visible_keyframes()
    }

    fn drag_started(&self) -> bool {
        matches!(self.gesture, Some(CanvasGesture::Dragging { .. }))
    }

    fn press_pointer(
        &mut self,
        event: &RegionEvent,
        point: RegionPoint,
        button: LogicalPointerButton,
        clicks: u8,
    ) -> RegionReply {
        let geometry = self.geometry();
        if button == LogicalPointerButton::Secondary && self.drag_started() {
            self.gesture = None;
            return commands_of(vec![AnimationEditorCommand::FinishDrag { cancelled: true }]);
        }
        if find_enabled_target_at(self.hits(), point).is_some()
            || self.point_in_sidebar(point)
            || geometry.header.contains(point)
        {
            return self.respond_with_widgets(event);
        }

        match button {
            LogicalPointerButton::Primary if self.editor.scrubs_frames() && geometry.scrub_strip.contains(point) => {
                self.begin_scrub(point, &geometry)
            }
            LogicalPointerButton::Primary if geometry.marker_band.is_some_and(|band| band.contains(point)) => {
                self.press_marker(point, &geometry)
            }
            LogicalPointerButton::Primary if geometry.in_canvas_body(point) && self.polls_key_selection() => {
                self.press_canvas(point, &geometry)
            }
            LogicalPointerButton::Primary
                if geometry.channel_list.contains(point) && self.modifiers.control && clicks < 2 =>
            {
                self.start_rename(point, &geometry)
            }
            LogicalPointerButton::Primary if geometry.channel_list.contains(point) => {
                self.click_channel(point, &geometry, clicks)
            }
            LogicalPointerButton::Secondary
                if self.modifiers.control
                    && geometry.in_canvas_body(point)
                    && self.editor != AnimationEditorKind::NonlinearAnimation
                    && self.polls_key_selection() =>
            {
                self.gesture = Some(CanvasGesture::Lasso { points: vec![point], deselect: self.modifiers.shift });

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            LogicalPointerButton::Middle if self.modifiers.option && geometry.channel_list.contains(point) => {
                self.view_channel_at(point, &geometry)
            }
            LogicalPointerButton::Middle if geometry.canvas.contains(point) => {
                self.gesture = Some(CanvasGesture::Pan { last: point });

                RegionReply::default()
            }
            LogicalPointerButton::Secondary
                if (self.modifiers.control || self.modifiers.command)
                    && geometry.in_canvas_body(point)
                    && matches!(self.editor, AnimationEditorKind::Graph | AnimationEditorKind::Drivers)
                    && self.snapshot.has_active_curve() =>
            {
                self.click_insert_at(point, &geometry)
            }
            LogicalPointerButton::Secondary
                if (self.modifiers.control || self.modifiers.command)
                    && geometry.in_canvas_body(point)
                    && self.editor.uses_values() =>
            {
                RegionReply::default()
            }
            LogicalPointerButton::Secondary
                if self.modifiers.shift
                    && !self.modifiers.control
                    && !self.modifiers.command
                    && !self.modifiers.option
                    && geometry.in_canvas_body(point)
                    && matches!(
                        self.editor,
                        AnimationEditorKind::DopeSheet | AnimationEditorKind::NonlinearAnimation
                    ) =>
            {
                self.begin_scrub(point, &geometry)
            }
            LogicalPointerButton::Secondary
                if self.modifiers.shift
                    && geometry.in_canvas_body(point)
                    && matches!(self.editor, AnimationEditorKind::Graph | AnimationEditorKind::Drivers) =>
            {
                self.set_cursor_at(point, &geometry)
            }
            LogicalPointerButton::Primary if self.zoom_border_armed && geometry.in_canvas_body(point) => {
                self.zoom_border_armed = false;
                self.gesture = Some(CanvasGesture::ZoomBox { start: point, current: point });

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            LogicalPointerButton::Secondary if geometry.canvas.contains(point) => {
                menu_at(self.editor.context_menu(), point)
            }
            LogicalPointerButton::Secondary if geometry.channel_list.contains(point) => {
                menu_at(self.editor.channel_context_menu(), point)
            }
            _ => self.respond_with_widgets(event),
        }
    }

    fn click_channel(&mut self, point: RegionPoint, geometry: &EditorGeometry, clicks: u8) -> RegionReply {
        let Some(row) = geometry.row_at(point.y, self.channel_scroll_points) else { return RegionReply::default() };
        let Some(line) = self.snapshot.channels.get(row) else { return RegionReply::default() };

        let channel = line.key.clone();
        let command = if clicks >= 2 {
            AnimationEditorCommand::SelectChannelKeys { channel, extend: self.modifiers.shift }
        } else {
            AnimationEditorCommand::ClickChannel {
                channel,
                extend: self.modifiers.shift,
                children_only: self.modifiers.command,
            }
        };

        commands_of(vec![command])
    }

    fn begin_scrub(&mut self, point: RegionPoint, geometry: &EditorGeometry) -> RegionReply {
        self.gesture_count += 1;

        let gesture = SCRUB_GESTURE_BASE + self.gesture_count;
        let frame = self.frame_under(point, geometry);

        self.gesture = Some(CanvasGesture::Scrub { gesture, frame });

        self.scrub_to(frame, gesture)
    }

    fn scrub_to(&mut self, frame: i64, gesture: u64) -> RegionReply {
        let shown_frame = frame as f32;
        if shown_frame == self.snapshot.current_frame {
            return RegionReply::default();
        }

        self.snapshot.current_frame = shown_frame;
        self.forget_layout();

        RegionReply {
            redraw: true,
            commands: vec![RegionCommand::SetProperty {
                field: FRAME_CURRENT_PATH.to_owned().into(),
                value: ShownValue::Whole(frame),
                gesture: Some(gesture),
            }],
            ..RegionReply::default()
        }
    }

    fn view_channel_at(&mut self, point: RegionPoint, geometry: &EditorGeometry) -> RegionReply {
        let Some(row) = geometry.row_at(point.y, self.channel_scroll_points) else { return RegionReply::default() };
        let Some(line) = self.snapshot.channels.get(row) else { return RegionReply::default() };

        let depth = line.depth;
        let under = self
            .snapshot
            .channels
            .iter()
            .skip(row)
            .take_while(|other| std::ptr::eq(*other, line) || other.depth > depth);
        let (first, last) = under
            .flat_map(|other| other.keys.iter())
            .fold((f32::MAX, f32::MIN), |(low, high), key| (low.min(key.frame), high.max(key.frame)));

        if first >= last {
            return RegionReply::default();
        }

        let margin = CHANNEL_VIEW_MARGIN * (last - first);

        self.frames = Some(FrameRange { first: first - margin, last: last + margin });

        if self.editor.uses_values() {
            self.values = Some(fitted_values_of(&self.snapshot, self.frames));
        }

        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn channels_select_filter(&self) -> RegionReply {
        let geometry = self.geometry();
        let popover = AnimationPopover::filters_of(self.editor);

        RegionReply {
            redraw: true,
            commands: vec![RegionCommand::OpenHostedPopover {
                popover: HostedPopoverOpening::Animation { popover, search_focused: true },
                below: PointRect::new(geometry.channel_list.x, geometry.channel_list.y, 1.0, 1.0),
            }],
            ..RegionReply::default()
        }
    }

    fn zoom_to_box(&mut self, geometry: &EditorGeometry, start: RegionPoint, end: RegionPoint) -> RegionReply {
        if !moved_far(start, end) {
            return RegionReply::default();
        }

        let axes = self.axes(geometry);
        let [first, last] = sorted_pair(axes.frame_at_x(start.x), axes.frame_at_x(end.x));
        let [bottom, top] = sorted_pair(axes.value_at_y(end.y), axes.value_at_y(start.y));

        self.frames = Some(FrameRange { first, last });

        if self.editor.uses_values() {
            self.values = Some(ValueRange { bottom, top });
        }

        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn view_current_frame(&mut self) -> RegionReply {
        let geometry = self.geometry();
        let shown = self.axes(&geometry).frames;
        let half = 0.5 * (shown.last - shown.first);
        let centre = self.snapshot.current_frame;

        self.frames = Some(FrameRange { first: centre - half, last: centre + half });
        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn selected_strip_extent(&self) -> Option<(f32, f32)> {
        let (first, last) = self
            .snapshot
            .channels
            .iter()
            .flat_map(|line| line.strips.iter())
            .filter(|strip| strip.selected)
            .fold((f32::MAX, f32::MIN), |(low, high), strip| (low.min(strip.start), high.max(strip.end)));

        (first < last).then_some((first, last))
    }

    fn view_selected_strips(&mut self) -> RegionReply {
        let Some((first, last)) = self.selected_strip_extent() else { return RegionReply::default() };

        let margin = CHANNEL_VIEW_MARGIN * (last - first);

        self.frames = Some(FrameRange { first: first - margin, last: last + margin });
        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn click_insert_at(&mut self, point: RegionPoint, geometry: &EditorGeometry) -> RegionReply {
        let axes = self.axes(geometry);
        let frame = axes.frame_at_x(point.x);
        let channel_value = axes.value_at_y(point.y);

        commands_of(vec![AnimationEditorCommand::ClickInsertKey { frame, channel_value, extend: self.modifiers.shift }])
    }

    fn set_cursor_at(&mut self, point: RegionPoint, geometry: &EditorGeometry) -> RegionReply {
        let axes = self.axes(geometry);
        let frame = axes.frame_at_x(point.x).round().clamp(-LARGEST_FRAME, LARGEST_FRAME) as i64;
        let cursor_value = axes.value_at_y(point.y);

        self.snapshot.current_frame = frame as f32;
        self.snapshot.cursor_value = cursor_value;
        self.forget_layout();
        if self.editor == AnimationEditorKind::Graph {
            return commands_of(vec![AnimationEditorCommand::SetGraphCursor { frame: frame as f32, cursor_value }]);
        }

        RegionReply {
            redraw: true,
            commands: vec![
                RegionCommand::SetProperty {
                    field: FRAME_CURRENT_PATH.to_owned().into(),
                    value: ShownValue::Whole(frame),
                    gesture: None,
                },
                RegionCommand::SetProperty {
                    field: CURSOR_VALUE.to_owned().into(),
                    value: ShownValue::Real(f64::from(cursor_value)),
                    gesture: None,
                },
            ],
            ..RegionReply::default()
        }
    }

    fn frame_under(&self, point: RegionPoint, geometry: &EditorGeometry) -> i64 {
        let frame = self.axes(geometry).frame_at_x(point.x);

        frame.round().clamp(-LARGEST_FRAME, LARGEST_FRAME) as i64
    }

    fn press_canvas(&mut self, point: RegionPoint, geometry: &EditorGeometry) -> RegionReply {
        let axes = self.axes(geometry);
        let picker =
            CanvasPicker { snapshot: &self.snapshot, geometry, axes: &axes, scroll_points: self.channel_scroll_points };
        let extend = self.modifiers.shift;
        let column = self.modifiers.option;
        let mut immediate = Vec::new();

        if self.editor == AnimationEditorKind::DopeSheet && column && (self.modifiers.command || self.modifiers.control)
        {
            let command = match picker.row_at(point.y) {
                Some(row) => Some(AnimationEditorCommand::SelectChannelKeys {
                    channel: self.snapshot.channels[row].key.clone(),
                    extend,
                }),
                None => (!extend).then_some(AnimationEditorCommand::DeselectAllKeys),
            };

            self.gesture = None;

            return commands_of(command.into_iter().collect());
        }

        if matches!(self.editor, AnimationEditorKind::DopeSheet | AnimationEditorKind::NonlinearAnimation)
            && !column
            && (self.modifiers.command || self.modifiers.control)
        {
            let before = axes.frame_at_x(point.x) < self.snapshot.current_frame;

            self.gesture = Some(CanvasGesture::Box {
                start: point,
                current: point,
                extend,
                deselect: true,
                click: Some(AnimationEditorCommand::SelectSideKeys { before, extend }),
            });

            return RegionReply::default();
        }

        let pending = match self.editor {
            AnimationEditorKind::DopeSheet => picker.key_at(point).map(|pick| {
                let click = AnimationEditorCommand::ClickKeys {
                    channel: self.snapshot.channels[pick.row].key.clone(),
                    frame: pick.frame,
                    threshold_frames: picker.key_threshold_frames(),
                    extend,
                    column,
                };
                (pick.selected, click, DragTarget::Keys)
            }),
            AnimationEditorKind::Graph | AnimationEditorKind::Drivers => picker.curve_point_at(point).map(|pick| {
                let click = AnimationEditorCommand::ClickCurvePoint {
                    curve: self.snapshot.curves[pick.curve].key.clone(),
                    frame: pick.frame,
                    part: pick.part,
                    extend,
                    column,
                };
                (pick.selected, click, DragTarget::Keys)
            }),
            AnimationEditorKind::NonlinearAnimation => picker.strip_at(point).map(|hit| {
                let strip = StripPick { channel: self.snapshot.channels[hit.row].key.clone(), strip: hit.strip };
                (hit.selected, AnimationEditorCommand::ClickStrip { strip: Some(strip), extend }, DragTarget::Strips)
            }),
        };

        match pending {
            Some((_, click, _)) if extend => {
                immediate.push(click);
                self.gesture = None;
            }
            Some((selected, click, target)) => {
                let on_release = if selected {
                    Some(click)
                } else {
                    immediate.push(click);
                    None
                };
                self.gesture = Some(CanvasGesture::PendingDrag { start: point, target, click: on_release });
            }
            None => {
                let click = self.empty_click(&picker, point);
                let deselect = self.modifiers.control || self.modifiers.command;
                let on_release = if deselect {
                    click
                } else {
                    immediate.extend(click);
                    None
                };

                self.gesture =
                    Some(CanvasGesture::Box { start: point, current: point, extend, deselect, click: on_release });
            }
        }

        commands_of(immediate)
    }

    fn empty_click(&self, picker: &CanvasPicker<'_>, point: RegionPoint) -> Option<AnimationEditorCommand> {
        let extend = self.modifiers.shift;
        let column = self.modifiers.option;

        match self.editor {
            AnimationEditorKind::DopeSheet => match picker.row_at(point.y) {
                Some(row) => Some(AnimationEditorCommand::ClickKeys {
                    channel: self.snapshot.channels[row].key.clone(),
                    frame: picker.axes.frame_at_x(point.x),
                    threshold_frames: picker.key_threshold_frames(),
                    extend,
                    column,
                }),
                None if column => Some(AnimationEditorCommand::ClickKeys {
                    channel: String::new(),
                    frame: picker.axes.frame_at_x(point.x),
                    threshold_frames: picker.key_threshold_frames(),
                    extend,
                    column: true,
                }),
                None => (!extend).then_some(AnimationEditorCommand::DeselectAllKeys),
            },
            AnimationEditorKind::Graph | AnimationEditorKind::Drivers => {
                (!extend).then_some(AnimationEditorCommand::DeselectAllKeys)
            }
            AnimationEditorKind::NonlinearAnimation => Some(AnimationEditorCommand::ClickStrip { strip: None, extend }),
        }
    }

    fn move_gesture(&mut self, point: RegionPoint) -> RegionReply {
        let geometry = self.geometry();

        match self.gesture.clone() {
            Some(CanvasGesture::Scrub { gesture, frame }) => {
                let under = self.frame_under(point, &geometry);
                if under == frame {
                    return RegionReply::default();
                }

                self.gesture = Some(CanvasGesture::Scrub { gesture, frame: under });

                self.scrub_to(under, gesture)
            }
            Some(CanvasGesture::Pan { last }) => {
                self.pan_by(point.x - last.x, point.y - last.y, &geometry);
                self.gesture = Some(CanvasGesture::Pan { last: point });

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            Some(CanvasGesture::ZoomBox { start, .. }) => {
                self.gesture = Some(CanvasGesture::ZoomBox { start, current: point });
                self.forget_layout();

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            Some(CanvasGesture::Box { start, extend, deselect, click, .. }) => {
                self.gesture = Some(CanvasGesture::Box { start, current: point, extend, deselect, click });
                self.forget_layout();

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            Some(CanvasGesture::PendingDrag { start, target, click }) => {
                if !moved_far(start, point) {
                    self.gesture = Some(CanvasGesture::PendingDrag { start, target, click });
                    return RegionReply::default();
                }

                self.gesture = Some(CanvasGesture::Dragging { start, target, sent: (0.0, 0.0) });

                let mut reply = self.update_drag(point, &geometry);

                reply.commands.insert(
                    0,
                    RegionCommand::RunOperator { operation: (AnimationEditorCommand::StartDrag { target }).into() },
                );

                reply
            }
            Some(CanvasGesture::Dragging { .. }) => self.update_drag(point, &geometry),
            Some(CanvasGesture::Lasso { mut points, deselect }) => {
                points.push(point);
                self.gesture = Some(CanvasGesture::Lasso { points, deselect });
                self.forget_layout();

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            None => RegionReply::default(),
        }
    }

    fn update_drag(&mut self, point: RegionPoint, geometry: &EditorGeometry) -> RegionReply {
        let Some(CanvasGesture::Dragging { start, target, sent }) = self.gesture.clone() else {
            return RegionReply::default();
        };

        let axes = self.axes(geometry);
        let moves_values = self.editor.moves_key_values() && target == DragTarget::Keys;
        let (frames, values) =
            drag_delta(moves_values, &axes, start, point, self.modifiers.control, self.snapshot.display.auto_lock_axis);
        if (frames, values) == sent {
            return RegionReply::default();
        }

        self.gesture = Some(CanvasGesture::Dragging { start, target, sent: (frames, values) });

        commands_of(vec![AnimationEditorCommand::UpdateDrag { frames, values, precise: self.modifiers.control }])
    }

    fn finish_gesture(&mut self, point: RegionPoint) -> RegionReply {
        let geometry = self.geometry();
        let finished = self.gesture.take();

        match finished {
            Some(CanvasGesture::Dragging { .. }) => {
                commands_of(vec![AnimationEditorCommand::FinishDrag { cancelled: false }])
            }
            Some(CanvasGesture::PendingDrag { click, .. }) => commands_of(click.into_iter().collect()),
            Some(CanvasGesture::Box { start, extend, deselect, click, .. }) => {
                self.forget_layout();
                if !moved_far(start, point) {
                    return commands_of(click.into_iter().collect());
                }

                commands_of(self.box_command(&geometry, start, point, extend, deselect).into_iter().collect())
            }
            Some(CanvasGesture::Lasso { points, deselect }) => {
                self.forget_layout();
                self.lasso_command(&geometry, &points, deselect)
            }
            Some(CanvasGesture::ZoomBox { start, .. }) => self.zoom_to_box(&geometry, start, point),
            Some(CanvasGesture::Scrub { .. } | CanvasGesture::Pan { .. }) | None => RegionReply::default(),
        }
    }

    fn box_command(
        &self,
        geometry: &EditorGeometry,
        start: RegionPoint,
        end: RegionPoint,
        extend: bool,
        deselect: bool,
    ) -> Option<AnimationEditorCommand> {
        let axes = self.axes(geometry);
        let picker =
            CanvasPicker { snapshot: &self.snapshot, geometry, axes: &axes, scroll_points: self.channel_scroll_points };
        let frames = sorted_pair(axes.frame_at_x(start.x), axes.frame_at_x(end.x));

        match self.editor {
            AnimationEditorKind::DopeSheet => {
                let (first, last) = picker.rows_between(start.y.min(end.y), start.y.max(end.y))?;

                Some(AnimationEditorCommand::BoxSelectKeys {
                    first_channel: self.snapshot.channels[first].key.clone(),
                    last_channel: self.snapshot.channels[last].key.clone(),
                    frames,
                    extend,
                    deselect,
                })
            }
            AnimationEditorKind::Graph | AnimationEditorKind::Drivers => {
                Some(AnimationEditorCommand::BoxSelectCurvePoints {
                    frames,
                    values: sorted_pair(axes.value_at_y(start.y), axes.value_at_y(end.y)),
                    extend,
                    deselect,
                })
            }
            AnimationEditorKind::NonlinearAnimation => {
                let (first, last) = picker.rows_between(start.y.min(end.y), start.y.max(end.y))?;

                Some(AnimationEditorCommand::BoxSelectStrips {
                    strips: picker.strips_in(first, last, frames),
                    extend,
                    deselect,
                })
            }
        }
    }

    fn magnify(&mut self, point: RegionPoint, scale_delta: f32) -> RegionReply {
        let geometry = self.geometry();
        let factor = 1.0 + scale_delta;
        if !geometry.canvas.contains(point) || factor <= 0.0 {
            return RegionReply::default();
        }

        let mut axes = self.axes(&geometry);

        axes.scale_frames(1.0 / factor, point.x);
        self.frames = Some(axes.frames);
        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn pan_by(&mut self, delta_x: f32, delta_y: f32, geometry: &EditorGeometry) {
        let mut axes = self.axes(geometry);

        if self.editor.uses_values() {
            axes.pan_by_points(delta_x, delta_y);
            self.values = Some(axes.values);
        } else {
            axes.pan_by_points(delta_x, 0.0);
            self.channel_scroll_points -= delta_y;
            self.clamp_channel_scroll();
        }

        self.frames = Some(axes.frames);
        self.forget_layout();
    }

    fn scroll(&mut self, point: RegionPoint, delta_x: f32, delta_y: f32) -> RegionReply {
        let geometry = self.geometry();
        if delta_x == 0.0 && delta_y == 0.0 {
            return RegionReply::default();
        }

        if geometry.header.contains(point) {
            if !self.header.scrolled(delta_x, delta_y) {
                return RegionReply::default();
            }

            self.forget_layout();

            return RegionReply { redraw: true, ..RegionReply::default() };
        }

        if let Some(sidebar) = geometry.sidebar.filter(|sidebar| sidebar.contains(point)) {
            let largest = (self.sidebar_content_points - sidebar.height).max(0.0);
            self.sidebar_scroll_points = (self.sidebar_scroll_points - delta_y).clamp(0.0, largest);
        } else if geometry.channel_list.contains(point) {
            self.channel_scroll_points -= delta_y;
            self.clamp_channel_scroll();
        } else if geometry.canvas.contains(point) {
            let zooms = self.modifiers.control || self.modifiers.command;
            let mut axes = self.axes(&geometry);

            if zooms {
                axes.zoom_frames(delta_y, point.x);
            } else if self.modifiers.option && self.editor.uses_values() {
                axes.zoom_values(delta_y, point.y);
            } else if self.editor.uses_values() {
                axes.pan_by_points(delta_x, delta_y);
            } else {
                axes.pan_by_points(delta_x, 0.0);
                self.channel_scroll_points -= delta_y;
                self.clamp_channel_scroll();
            }

            self.frames = Some(axes.frames);

            if self.editor.uses_values() {
                self.values = Some(axes.values);
            }
        } else {
            return RegionReply::default();
        }

        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }
}

fn drag_delta(
    moves_values: bool,
    axes: &CanvasAxes,
    start: RegionPoint,
    point: RegionPoint,
    precise: bool,
    auto_lock_axis: bool,
) -> (f32, f32) {
    let raw_frames = (point.x - start.x) / axes.points_per_frame();
    let frames = if precise { raw_frames } else { raw_frames.round() };
    if !moves_values {
        return (frames, 0.0);
    }

    let values = (start.y - point.y) / axes.points_per_value();
    if !auto_lock_axis {
        return (frames, values);
    }

    if (point.x - start.x).abs() >= (point.y - start.y).abs() { (frames, 0.0) } else { (0.0, values) }
}
