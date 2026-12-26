use crate::hit_path::hit_list::WidgetKind;
use crate::hit_path::hit_list::{HitAction, HitTarget};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::hit_lookup::{find_enabled_target_at, find_target_with_control};
use crate::popup::popup_identity::PopupIdentity;
use melyth_actions::data::file_actions::file_action::FileAction;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions_core::uv::uv_action::{UvAction, UvSelectOperation};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::menu_choice::MenuChoice;
use crate::image_editor::canvas_gestures::{
    CanvasGesture, cancel_canvas, finish_annotate, move_canvas, press_canvas, press_grab_clone, release_canvas,
    repeat_held_dab, repeats_while_held,
};
use crate::image_editor::engine_request::ImageEditorCommand;
use crate::image_editor::gesture_context::{GESTURE_BASE, GestureContext};
use crate::image_editor::image_editor_controls::ImageEditorPress;
use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::image_editor::image_field::ImageField;
use crate::image_editor::image_menu_effect::{ImageCursorSnapTarget, LocalToggle, MenuEffect};
use crate::image_editor::image_menu_item::ImageMenuItem;
use crate::image_editor::image_view_actions::{ImageViewAction, apply_view_action, navigates, pan_view, zoom_view};
use crate::image_editor::mask_gestures::MaskGesture;
use crate::image_editor::menu_operations::menu_effect;
use crate::image_editor::paint_header_layout::{colour_of, paint_row_of};
use crate::image_editor::popover_layout::{OpenPopover, PopoverKind};
use crate::image_editor::uv_editor_tools::{OneShotSelect, UvModalKind};
use crate::image_editor::uv_modal::{PICK_RADIUS_POINTS, UvModal, begin_gesture, end_gesture};
use crate::image_editor::uv_sculpt_radial::{begin_sculpt_radial, confirm_sculpt_radial, sculpt_radial_target_of};
use crate::image_editor::uv_stitch_modal::stitched;
use crate::image_editor::widget_commands::{
    WidgetCommandContext, open_new_image_dialog, open_resize_dialog, translate_widget_command,
};
use crate::region::annotation_canvas::moved_annotation;
use melyth_actions::data::file_actions::file_action::CurvesPoint;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::radial_control::RadialControlTarget;

const DRAG_ZOOM_PER_POINT: f64 = 0.01;
const SCROLL_ZOOM_PER_POINT: f64 = 0.01;

fn engine(command: &ImageEditorCommand) -> RegionCommand {
    RegionCommand::RunOperator { operation: command.clone().into() }
}

fn redraw_with(commands: Vec<RegionCommand>) -> RegionReply {
    RegionReply { redraw: true, commands, ..RegionReply::default() }
}

impl ImageEditorRegion {
    pub fn respond_to_event(&mut self, event: &RegionEvent) -> RegionReply {
        if matches!(event, RegionEvent::PointerPressed { .. }) {
            self.mask_press = None;
        }

        let reply = self.answer_event(event);

        if matches!(event, RegionEvent::PointerReleased { .. } | RegionEvent::PointerLeft) {
            self.mask_press = None;
        }

        reply
    }

    fn answer_event(&mut self, event: &RegionEvent) -> RegionReply {
        if let Some(reply) = self.respond_while_renaming(event) {
            return reply;
        }
        if let Some(reply) = self.respond_in_tool_panels(event) {
            return reply;
        }

        let editing_text = self.behaviour.states().editing.widget.is_some();

        match event {
            RegionEvent::Resized { width_points, height_points, pixels_per_point } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.pixels_per_point = f64::from(*pixels_per_point);
                self.forget_layout();

                redraw_with(Vec::new())
            }
            RegionEvent::PointerMoved { point, modifiers } => {
                self.pointer = Some(*point);
                self.modifiers = *modifiers;

                self.move_pointer(event, *point)
            }
            RegionEvent::PointerPressed { point, button, modifiers, clicks } if !editing_text => {
                self.pointer = Some(*point);
                self.modifiers = *modifiers;
                if let Some(reply) = self.start_slot_rename(*point, *clicks) {
                    return reply;
                }

                self.press_pointer(event, *point, *button)
            }
            RegionEvent::PointerReleased { point, modifiers, .. } if self.gesture.is_some() => {
                self.modifiers = *modifiers;
                self.release_pointer(*point)
            }
            RegionEvent::PointerLeft => {
                self.pointer = None;
                self.forget_layout();

                self.respond_with_widgets(event)
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points }
            | RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, .. }
                if self.geometry().header.contains(*point)
                    || self.geometry().tool_settings.is_some_and(|strip| strip.contains(*point)) =>
            {
                if let Some(reply) = self.step_render_slot(*point, *delta_y_points) {
                    return reply;
                }

                let over_tool_settings = self.geometry().tool_settings.is_some_and(|strip| strip.contains(*point));

                self.scroll_header_strip(over_tool_settings, *delta_x_points, *delta_y_points)
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => {
                self.scroll(*point, *delta_x_points, *delta_y_points)
            }
            RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers } => {
                self.modifiers = *modifiers;
                self.scroll(*point, *delta_x_points, *delta_y_points)
            }
            RegionEvent::Magnified { point, scale_delta } => self.magnify(*point, *scale_delta),
            RegionEvent::KeyPressed { key, modifiers } if !editing_text => {
                self.modifiers = *modifiers;
                self.press_key(event, key, *modifiers)
            }
            RegionEvent::MenuChosen {
                choice: MenuChoice::Region(PressedOperation::ImagePress(ImageEditorPress::MenuItem(menu_item))),
                ..
            } => {
                let commands = self.apply_menu_item(*menu_item);

                self.forget_layout();

                redraw_with(commands)
            }
            RegionEvent::ColourChosen { control_id, colour } => self.choose_colour(control_id, *colour),
            _ => self.respond_with_widgets(event),
        }
    }

    fn step_render_slot(&mut self, point: RegionPoint, delta_y_points: f32) -> Option<RegionReply> {
        if delta_y_points == 0.0 {
            return None;
        }

        let target = find_enabled_target_at(&self.laid_out.hits, point)?;
        let HitAction::SetProperty { field, .. } = &target.action else { return None };
        if ImageField::of_key(field.key()) != Some(ImageField::RenderSlotMenu) {
            return None;
        }

        let cycled = InterfaceAction::CycleRenderSlot { reverse: delta_y_points > 0.0 };

        Some(redraw_with(vec![engine(&ImageEditorCommand::Apply(Box::new(Action::Interface(cycled))))]))
    }

    pub(super) fn gesture_context(&mut self) -> GestureContext<'_> {
        let view = self.view_transform();
        let shows_node_gizmo = self.shows_node_gizmo();

        GestureContext {
            snapshot: &self.snapshot,
            settings: &mut self.settings,
            view,
            modifiers: self.modifiers,
            gesture_count: &mut self.gesture_count,
            shows_node_gizmo,
            area_key: &self.area_key,
        }
    }

    fn follows_pointer(&self) -> bool {
        matches!(&self.gesture, Some(CanvasGesture::Modal(modal)) if modal.follows_pointer)
            || matches!(&self.gesture, Some(CanvasGesture::Annotate(annotation)) if annotation.is_polygon())
            || matches!(&self.gesture, Some(CanvasGesture::Radial(_) | CanvasGesture::Stitch(_)))
            || self.follows_mask_drag()
    }

    fn move_pointer(&mut self, event: &RegionEvent, point: RegionPoint) -> RegionReply {
        let Some(mut gesture) = self.gesture.take() else {
            let reply = self.respond_with_widgets(event);
            if self.brush_follows_pointer() {
                self.forget_layout();
                return RegionReply { redraw: true, ..reply };
            }
            return reply;
        };

        let commands = match &mut gesture {
            CanvasGesture::Pan { last, zooms } => {
                let transform = self.view_transform();

                if *zooms {
                    let factor = 1.0 + f64::from((point.x - last.x) - (point.y - last.y)) * DRAG_ZOOM_PER_POINT;
                    zoom_view(&mut self.settings, &transform, transform.zoom * factor, Some(point));
                } else {
                    pan_view(&mut self.settings, &transform, point.x - last.x, point.y - last.y);
                }

                *last = point;

                Vec::new()
            }
            _ => {
                let mut context = self.gesture_context();
                move_canvas(&mut context, &mut gesture, point)
            }
        };

        self.gesture = Some(gesture);
        self.forget_layout();

        redraw_with(commands.iter().map(engine).collect())
    }

    fn brush_follows_pointer(&self) -> bool {
        self.snapshot.shows_uv_editing()
            && (self.settings.uv_tool.sculpt_brush().is_some()
                || self.settings.uv_tool == crate::image_editor::uv_editor_tools::UvEditorTool::SelectCircle)
    }

    fn press_pointer(&mut self, event: &RegionEvent, point: RegionPoint, button: LogicalPointerButton) -> RegionReply {
        if self.follows_pointer() {
            if button == LogicalPointerButton::Primary
                && let Some(CanvasGesture::Annotate(annotation)) = &mut self.gesture
            {
                moved_annotation(annotation, point, self.modifiers);
                annotation.add_corner();
                self.forget_layout();

                return redraw_with(Vec::new());
            }

            if button == LogicalPointerButton::Middle && self.stitch_request().is_some() {
                return RegionReply::default();
            }

            let cancels = button != LogicalPointerButton::Primary;

            return self.finish_modal(cancels);
        }
        if let Some(commands) = self.press_waiting_mask(point, button) {
            return redraw_with(commands.iter().map(engine).collect());
        }
        if let Some(rect) = self.popover_rect {
            if rect.contains(point) {
                return self.press_widget(event, point);
            }
            if self.popover.as_ref().is_some_and(|open| open.kind.is_dialog()) {
                return RegionReply::default();
            }

            self.popover = None;
            self.forget_layout();

            return redraw_with(Vec::new());
        }

        let geometry = self.geometry();
        let on_widget = find_enabled_target_at(&self.laid_out.hits, point).is_some();
        let in_canvas = geometry.canvas.contains(point);

        match button {
            LogicalPointerButton::Middle if in_canvas && navigates(&self.snapshot) => {
                let zooms = self.modifiers.command || self.modifiers.control;

                self.gesture = Some(CanvasGesture::Pan { last: point, zooms });

                RegionReply::default()
            }
            LogicalPointerButton::Primary if !on_widget && in_canvas => {
                let mut context = self.gesture_context();
                let (gesture, commands) = press_canvas(&mut context, point);

                self.gesture = gesture;
                self.leave_mask_press(point);
                self.forget_layout();

                redraw_with(commands.iter().map(engine).collect())
            }
            LogicalPointerButton::Secondary
                if in_canvas
                    && self.snapshot.in_edit_mode
                    && self.gesture.is_none()
                    && (self.modifiers.command || self.modifiers.control) =>
            {
                let operation = if self.modifiers.shift { UvSelectOperation::Subtract } else { UvSelectOperation::Add };

                self.gesture = Some(CanvasGesture::Lasso { points: vec![point], operation });
                self.forget_layout();

                RegionReply::default()
            }
            LogicalPointerButton::Secondary
                if in_canvas
                    && !on_widget
                    && self.edits_masks()
                    && self.gesture.is_none()
                    && (self.modifiers.option || !(self.modifiers.command || self.modifiers.control)) =>
            {
                self.mask_press = Some(point);

                self.press_widget(event, point)
            }
            LogicalPointerButton::Secondary
                if in_canvas
                    && !self.snapshot.in_edit_mode
                    && self.settings.image.is_some()
                    && (self.modifiers.command || self.modifiers.control || self.modifiers.shift) =>
            {
                let commands = self.set_curves_point(point);

                redraw_with(commands)
            }
            LogicalPointerButton::Secondary if !on_widget && in_canvas && self.gesture.is_none() => {
                let mut context = self.gesture_context();
                let Some((gesture, commands)) = press_grab_clone(&mut context, point) else {
                    return self.press_widget(event, point);
                };

                self.gesture = Some(gesture);
                self.forget_layout();

                redraw_with(commands.iter().map(engine).collect())
            }
            LogicalPointerButton::Secondary if self.gesture.is_some() => {
                let commands =
                    self.gesture.take().map(|gesture| cancel_canvas(&mut self.settings, gesture)).unwrap_or_default();

                self.forget_layout();

                redraw_with(commands.iter().map(engine).collect())
            }
            _ => self.press_widget(event, point),
        }
    }

    fn press_widget(&mut self, event: &RegionEvent, point: RegionPoint) -> RegionReply {
        let colour_target = find_enabled_target_at(&self.laid_out.hits, point)
            .filter(|target| target.kind == WidgetKind::Colour)
            .map(|target| (target.control_id.clone(), target.rect, target.picks_alpha(), colour_field_of(target)));

        match colour_target {
            Some((control_id, rect, has_alpha, field)) => {
                self.picked_colour_field = field;

                let colour = self.colour_of(field, &control_id);

                RegionReply {
                    commands: vec![RegionCommand::OpenColourPicker { control_id, colour, has_alpha, below: rect }],
                    ..RegionReply::default()
                }
            }
            None => self.respond_with_widgets(event),
        }
    }

    fn colour_of(&self, field: Option<ImageField>, control_id: &str) -> Rgba {
        let rgba = match (field, &self.popover) {
            (Some(ImageField::NewImageColour), Some(OpenPopover { kind: PopoverKind::NewImage(draft), .. })) => {
                draft.colour
            }
            (Some(ImageField::GeneratedColour), _) => {
                self.snapshot.details.as_ref().map_or([0.0, 0.0, 0.0, 1.0], |details| details.generated.colour)
            }
            _ => paint_row_of(&self.snapshot, control_id).map_or([0.0, 0.0, 0.0, 1.0], colour_of),
        };

        Rgba::new(rgba[0], rgba[1], rgba[2], rgba[3])
    }

    fn choose_colour(&mut self, control_id: &str, colour: Rgba) -> RegionReply {
        let rgba = [colour.red, colour.green, colour.blue, colour.alpha];

        match self.picked_colour_field {
            Some(ImageField::NewImageColour) => {
                if let Some(OpenPopover { kind: PopoverKind::NewImage(draft), .. }) = &mut self.popover {
                    draft.colour = rgba;
                }

                self.forget_layout();

                redraw_with(Vec::new())
            }
            Some(ImageField::GeneratedColour) => {
                let Some(image) = self.settings.image else { return RegionReply::default() };

                let command = ImageEditorCommand::Apply(Box::new(Action::File(FileAction::SetImageSettings {
                    image,
                    name: None,
                    fake_user: None,
                    source: None,
                    filepath: None,
                    colour_space: None,
                    alpha_mode: None,
                    use_view_as_render: None,
                    use_half_precision: None,
                    seam_margin: None,
                    display_aspect: None,
                    use_multiview: None,
                    views_format: None,
                    stereo_3d_format: None,
                    generated_width: None,
                    generated_height: None,
                    generated_type: None,
                    generated_float: None,
                    generated_color: Some(rgba),
                    frame_duration: None,
                    frame_start: None,
                    frame_offset: None,
                    use_cyclic: None,
                    use_auto_refresh: None,
                    use_deinterlace: None,
                })));

                redraw_with(vec![engine(&command)])
            }
            _ if paint_row_of(&self.snapshot, control_id).is_some() => {
                let shown = ShownValue::Reals(rgba[..3].iter().map(|channel| f64::from(*channel)).collect());
                redraw_with(vec![RegionCommand::SetProperty { field: control_id.into(), value: shown, gesture: None }])
            }
            _ => RegionReply::default(),
        }
    }

    fn release_pointer(&mut self, point: RegionPoint) -> RegionReply {
        if self.follows_pointer() || self.waiting_mask_pick().is_some() {
            return RegionReply::default();
        }
        let Some(gesture) = self.gesture.take() else { return RegionReply::default() };

        self.wait_for_next_circle(&gesture);

        let mut context = self.gesture_context();
        let commands = release_canvas(&mut context, gesture, point);

        self.forget_layout();

        redraw_with(commands.iter().map(engine).collect())
    }

    fn finish_modal(&mut self, cancels: bool) -> RegionReply {
        let commands = match self.gesture.take() {
            Some(CanvasGesture::Modal(modal)) => {
                vec![ImageEditorCommand::Apply(Box::new(Action::Interface(InterfaceAction::EndGesture {
                    gesture: modal.gesture,
                    cancel: cancels,
                })))]
            }
            Some(CanvasGesture::Annotate(annotation)) => finish_annotate(&self.gesture_context(), &annotation),
            Some(CanvasGesture::Mask(MaskGesture::Drag { drag, .. })) if !cancels => {
                vec![end_gesture(drag.gesture(), false)]
            }
            Some(CanvasGesture::Radial(radial)) if !cancels => confirm_sculpt_radial(&radial),
            Some(CanvasGesture::Stitch(stitch)) if !cancels => {
                vec![stitched(&stitch, self.snapshot.uv_stitch.as_ref())]
            }
            Some(other) if cancels => cancel_canvas(&mut self.settings, other),
            _ => Vec::new(),
        };

        self.forget_layout();

        redraw_with(commands.iter().map(engine).collect())
    }

    fn begin_radial(&mut self, target: RadialControlTarget) -> Vec<RegionCommand> {
        let Some(pointer) = self.pointer.filter(|point| self.geometry().canvas.contains(*point)) else {
            return Vec::new();
        };
        if self.gesture.is_some() {
            return Vec::new();
        }

        self.gesture_count += 1;

        let gesture = GESTURE_BASE + self.gesture_count;

        self.gesture = begin_sculpt_radial(&self.snapshot.uv_sculpt, target, pointer, self.pixels_per_point, gesture)
            .map(CanvasGesture::Radial);
        self.forget_layout();

        Vec::new()
    }

    fn start_modal(&mut self, kind: UvModalKind, rips: bool) -> Vec<RegionCommand> {
        let Some(pointer) = self.pointer.filter(|point| self.geometry().canvas.contains(*point)) else {
            return Vec::new();
        };
        if !self.snapshot.shows_uv_editing() || self.gesture.is_some() {
            return Vec::new();
        }

        self.gesture_count += 1;

        let gesture = GESTURE_BASE + self.gesture_count;
        let view = self.view_transform();
        let mut modal = UvModal::new(kind, gesture, pointer, &self.snapshot, &self.settings, &view);

        modal.follows_pointer = true;

        let mut commands = begin_gesture(gesture, &self.area_key);

        if rips {
            let ripped = UvAction::Rip { location: view.uv_at(pointer), gesture: Some(gesture) };

            commands.push(ImageEditorCommand::Apply(Box::new(Action::Uv(ripped))));
        }

        self.gesture = Some(CanvasGesture::Modal(modal));

        commands.iter().map(engine).collect()
    }

    fn snap_cursor(&mut self, snap: ImageCursorSnapTarget) {
        let size = self.menu_context().image_size_pixels;
        let cursor = &mut self.settings.uv_cursor;

        match snap {
            ImageCursorSnapTarget::Pixels => {
                cursor[0] = ((f64::from(cursor[0]) * size[0]).round() / size[0]) as f32;
                cursor[1] = ((f64::from(cursor[1]) * size[1]).round() / size[1]) as f32;
            }
            ImageCursorSnapTarget::Selected => {
                if let Some((low, high)) = self.snapshot.selected_uv_bounds() {
                    *cursor = [0.5 * (low[0] + high[0]), 0.5 * (low[1] + high[1])];
                }
            }
            ImageCursorSnapTarget::Origin => *cursor = [0.0, 0.0],
        }
    }

    fn toggle_local(&mut self, toggle: LocalToggle) {
        let settings = &mut self.settings;

        match toggle {
            LocalToggle::Sidebar => settings.shows_sidebar = !settings.shows_sidebar,
            LocalToggle::Toolbar => settings.shows_toolbar = !settings.shows_toolbar,
            LocalToggle::ToolSettings => settings.shows_tool_settings = !settings.shows_tool_settings,
            LocalToggle::Metadata => settings.shows_metadata = !settings.shows_metadata,
            LocalToggle::LockBounds => settings.locks_bounds = !settings.locks_bounds,
            LocalToggle::LiveUnwrap => settings.live_unwrap = !settings.live_unwrap,
        }
    }

    pub fn wants_frames(&self) -> bool {
        repeats_while_held(self.gesture.as_ref())
    }

    pub fn advance_time(&mut self, elapsed_seconds: f32) -> RegionReply {
        let (Some(gesture), Some(pointer)) = (self.gesture.take(), self.pointer) else { return RegionReply::default() };
        if elapsed_seconds <= 0.0 {
            self.gesture = Some(gesture);
            return RegionReply::default();
        }

        let context = self.gesture_context();
        let commands = repeat_held_dab(&context, &gesture, pointer);

        self.gesture = Some(gesture);

        redraw_with(commands.iter().map(engine).collect())
    }

    fn set_curves_point(&mut self, point: RegionPoint) -> Vec<RegionCommand> {
        let Some(image) = self.settings.image else { return Vec::new() };

        let pixel = self.view_transform().pixel_at(point);
        let white = self.modifiers.shift;
        let point = if white { CurvesPoint::WhitePoint } else { CurvesPoint::BlackPoint };
        let picked = FileAction::SetCurvesPoint {
            image,
            x: pixel[0].max(0.0) as u32,
            y: pixel[1].max(0.0) as u32,
            size: 1,
            point,
        };

        vec![engine(&ImageEditorCommand::Apply(Box::new(Action::File(picked))))]
    }

    pub fn navigate_view(&mut self, action: ImageViewAction) -> bool {
        let transform = self.view_transform();
        let navigated = apply_view_action(&mut self.settings, &self.snapshot, &transform, action, self.pointer);

        if navigated {
            self.forget_layout();
        }

        navigated
    }

    pub fn apply_menu_item(&mut self, menu_item: ImageMenuItem) -> Vec<RegionCommand> {
        let effect = menu_effect(menu_item, &self.menu_context());

        self.forget_layout();

        match effect {
            MenuEffect::View(action) => {
                let transform = self.view_transform();

                apply_view_action(&mut self.settings, &self.snapshot, &transform, action, self.pointer);
            }
            MenuEffect::Toggle(toggle) => self.toggle_local(toggle),
            MenuEffect::Command(command) => return vec![engine(&command)],
            MenuEffect::StartModal(kind) => return self.start_modal(kind, false),
            MenuEffect::Stitch => self.start_stitch(),
            MenuEffect::RipMove => return self.start_modal(UvModalKind::Move, true),
            MenuEffect::OneShot(one_shot) => self.settings.one_shot_select = one_shot,
            MenuEffect::Box(purpose) => self.settings.boxing = Some(purpose),
            MenuEffect::NewImage => open_new_image_dialog(&mut self.popover),
            MenuEffect::ResizeImage => open_resize_dialog(&mut self.popover, &self.snapshot),
            MenuEffect::OpenCachedRender => {
                if let Some(render) = self.snapshot.images.iter().find(|entry| entry.is_render_result) {
                    self.settings.show_image(Some(render.id));
                }

                return vec![engine(&ImageEditorCommand::Apply(Box::new(Action::Interface(
                    InterfaceAction::OpenCachedRender,
                ))))];
            }
            MenuEffect::SnapCursor(snap) => self.snap_cursor(snap),
            MenuEffect::Host(operation) => return vec![RegionCommand::RunOperator { operation }],
            MenuEffect::Unavailable => {}
        }

        Vec::new()
    }

    fn scroll(&mut self, point: RegionPoint, delta_x: f32, delta_y: f32) -> RegionReply {
        if let Some(reply) = self.scroll_stitch_limit(delta_y) {
            return reply;
        }
        if self.scroll_mask_circle(delta_y) {
            return redraw_with(Vec::new());
        }

        let geometry = self.geometry();
        if let Some(sidebar) = geometry.sidebar.filter(|sidebar| sidebar.contains(point)) {
            let largest = (self.sidebar_content_points - sidebar.height).max(0.0);

            self.sidebar_scroll_points = (self.sidebar_scroll_points - delta_y).clamp(0.0, largest);
            self.forget_layout();

            return redraw_with(Vec::new());
        }
        if !geometry.canvas.contains(point) || !navigates(&self.snapshot) || (delta_x == 0.0 && delta_y == 0.0) {
            return RegionReply::default();
        }

        let transform = self.view_transform();

        if self.modifiers.command || self.modifiers.control {
            let factor = 1.0 + f64::from(delta_y) * SCROLL_ZOOM_PER_POINT;
            zoom_view(&mut self.settings, &transform, transform.zoom * factor, Some(point));
        } else {
            pan_view(&mut self.settings, &transform, delta_x, delta_y);
        }

        self.forget_layout();

        redraw_with(Vec::new())
    }

    fn magnify(&mut self, point: RegionPoint, scale_delta: f32) -> RegionReply {
        let geometry = self.geometry();
        if !geometry.canvas.contains(point) || !navigates(&self.snapshot) || scale_delta == 0.0 {
            return RegionReply::default();
        }

        let transform = self.view_transform();

        zoom_view(&mut self.settings, &transform, transform.zoom * (1.0 + f64::from(scale_delta)), Some(point));
        self.forget_layout();

        redraw_with(Vec::new())
    }

    fn uv_key(&mut self, key: &str, modifiers: KeyModifiers) -> Option<Vec<RegionCommand>> {
        if self.settings.uv_tool.sculpt_brush().is_some()
            && let Some(target) = sculpt_radial_target_of(key, modifiers)
        {
            return Some(self.begin_radial(target));
        }

        let commanded = modifiers.command || modifiers.control;
        let menu_item = match key {
            "g" if !commanded => ImageMenuItem::TransformTranslate,
            "r" if !commanded => ImageMenuItem::TransformRotate,
            "s" if !commanded => ImageMenuItem::TransformResize,
            "v" if modifiers.option => ImageMenuItem::UvStitch,
            "v" if !commanded => ImageMenuItem::UvRipMove,
            "a" if modifiers.option => ImageMenuItem::UvSelectAllDeselect,
            "a" => ImageMenuItem::UvSelectAllSelect,
            "i" if commanded => ImageMenuItem::UvSelectAllInvert,
            "l" if commanded => ImageMenuItem::UvSelectLinked,
            "b" => ImageMenuItem::UvSelectBox,
            "c" => ImageMenuItem::UvSelectCircle,
            "p" => ImageMenuItem::UvPin,
            "h" if modifiers.shift => ImageMenuItem::UvHideUnselected,
            "h" if modifiers.option => ImageMenuItem::UvReveal,
            "h" => ImageMenuItem::UvHide,
            "u" => ImageMenuItem::UvUnwrap,
            "l" => {
                let view = self.view_transform();
                let location = view.uv_at(self.pointer?);
                let radius = PICK_RADIUS_POINTS / view.image_rect().width.max(1.0);
                let picked = UvAction::SelectLinkedPick {
                    location,
                    radius: Some(radius),
                    extend: None,
                    deselect: Some(modifiers.shift),
                    delimit: Vec::new(),
                };

                return Some(vec![engine(&ImageEditorCommand::Apply(Box::new(Action::Uv(picked))))]);
            }
            _ => return None,
        };

        Some(self.apply_menu_item(menu_item))
    }

    fn press_key(&mut self, event: &RegionEvent, key: &str, modifiers: KeyModifiers) -> RegionReply {
        let commanded = modifiers.command || modifiers.control;

        if key == "escape" {
            if self.gesture.is_some() {
                return self.finish_modal(true);
            }
            if self.popover.take().is_some()
                || self.settings.one_shot_select != OneShotSelect::None
                || self.settings.boxing.is_some()
            {
                self.settings.one_shot_select = OneShotSelect::None;
                self.settings.boxing = None;
                self.settings.draws_sample_line = false;
                self.forget_layout();

                return redraw_with(Vec::new());
            }
        }
        if (key == "return" || key == "enter") && self.follows_pointer() {
            return self.finish_modal(false);
        }
        if self.holds_mask_keys() {
            let ends = key == "return" || key == "enter";

            return if ends { self.finish_modal(true) } else { RegionReply::default() };
        }
        if let Some(reply) = self.press_stitch_key(key, modifiers) {
            return reply;
        }

        let view_item = match key {
            "home" => Some(ImageMenuItem::ImageViewAll),
            "." if !commanded => Some(ImageMenuItem::ImageViewSelected),
            "=" | "+" => Some(ImageMenuItem::ImageViewZoomIn),
            "-" => Some(ImageMenuItem::ImageViewZoomOut),
            "1" => Some(ImageMenuItem::ImageViewZoomRatio11),
            "2" if commanded => Some(ImageMenuItem::ImageViewZoomRatio21),
            "4" if commanded => Some(ImageMenuItem::ImageViewZoomRatio41),
            "8" if commanded => Some(ImageMenuItem::ImageViewZoomRatio81),
            "2" => Some(ImageMenuItem::ImageViewZoomRatio12),
            "4" => Some(ImageMenuItem::ImageViewZoomRatio14),
            "8" => Some(ImageMenuItem::ImageViewZoomRatio18),
            "c" if modifiers.shift => Some(ImageMenuItem::ImageViewCursorCenter),
            "n" if modifiers.option && !commanded && !modifiers.shift && !self.edits_masks() => {
                Some(ImageMenuItem::ImageNew)
            }
            "n" if !commanded && !modifiers.option && !modifiers.shift => Some(ImageMenuItem::PropertyShowRegionUi),
            "t" if !commanded && !modifiers.option && !modifiers.shift => {
                Some(ImageMenuItem::PropertyShowRegionToolbar)
            }
            _ => None,
        };
        if let Some(menu_item) = view_item {
            let commands = self.apply_menu_item(menu_item);

            return redraw_with(commands);
        }
        if self.snapshot.shows_uv_editing()
            && let Some(commands) = self.uv_key(key, modifiers)
        {
            return redraw_with(commands);
        }

        self.respond_with_widgets(event)
    }

    pub fn respond_with_widgets(&mut self, event: &RegionEvent) -> RegionReply {
        let states_before = self.behaviour.states().clone();
        let answered = self.behaviour.respond(event, &self.laid_out.hits);
        let mut reply = RegionReply {
            redraw: answered.redraw,
            cursor: answered.cursor,
            tooltip: answered.tooltip,
            commands: Vec::new(),
            hides_cursor: answered.hides_cursor,
        };
        let transform = self.view_transform();
        let settings_before = self.settings.clone();
        let popover_before = self.popover.clone();
        let closed_before = self.closed_panels.len();
        let confirming_new_image = matches!(&self.popover, Some(OpenPopover { kind: PopoverKind::NewImage(_), .. }));

        for command in answered.commands {
            if let RegionCommand::RunOperator {
                operation: operation @ PressedOperation::ImagePress(ImageEditorPress::OpenMenu(menu)),
            } = &command
            {
                let id = operation.control_id();
                let anchor =
                    find_target_with_control(&self.laid_out.hits, &id).map_or(self.menu_anchor, |target| target.rect);

                self.menu_anchor = anchor;
                self.opened_menu = Some(*menu);
                reply.commands.push(RegionCommand::OpenPopup { popup: PopupIdentity::ImageMenu(*menu), anchor });

                continue;
            }

            let mut context = WidgetCommandContext {
                settings: &mut self.settings,
                snapshot: &self.snapshot,
                closed_panels: &mut self.closed_panels,
                transform: &transform,
                uv_vertex_sent: &mut self.uv_vertex_sent,
                popover: &mut self.popover,
                hits: &self.laid_out.hits,
                modifiers: self.modifiers,
            };

            reply.commands.extend(translate_widget_command(&mut context, command));
        }

        if confirming_new_image && self.popover.is_none() && !reply.commands.is_empty() {
            self.shows_next_new_image = true;
        }

        if &states_before != self.behaviour.states()
            || settings_before != self.settings
            || popover_before != self.popover
            || closed_before != self.closed_panels.len()
            || !reply.commands.is_empty()
        {
            self.forget_layout();
            reply.redraw = true;
        }

        self.tooltip.clone_from(&reply.tooltip);

        reply
    }
}

fn colour_field_of(target: &HitTarget) -> Option<ImageField> {
    let HitAction::SetProperty { field, .. } = &target.action else { return None };

    ImageField::of_key(field.key())
}
