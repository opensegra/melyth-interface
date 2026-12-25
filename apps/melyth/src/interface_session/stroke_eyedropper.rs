use super::*;
use melyth_interface::hit_path::region_event::LogicalPointerButton;
use melyth_interface::screen::eyedropper_input::drawn_colour_at;
use melyth_interface::text_editors::info_log::InfoReportKind;
use melyth_interface::window_bars::status_bar_snapshot::StatusHint;
use melyth_interface_orchestrator::ffi_view::view::view_core::CapturedFrame;
use melyth_interface_orchestrator::stroke_eyedropper::{
    StrokeEyedropper, frame_color_at, linear_color_of, sampled_colors_for,
};

#[derive(Default)]
pub struct OpenStrokeEyedropper {
    sampled: StrokeEyedropper,
    seen_view: Option<(u32, CapturedFrame)>,
}

impl InterfaceSession {
    pub(super) fn ran_stroke_eyedropper(&mut self, operation: &PressedOperation) -> Option<bool> {
        if operation.operator() != Some(OperatorId::UI_EYEDROPPER_GREASE_PENCIL_COLOR) {
            return None;
        }

        let mut opened = OpenStrokeEyedropper::default();

        if let Some(point) = self.last_pointer_point {
            self.sample_strokes_under(&mut opened, point);
        }

        self.dialogs.stroke_eyedropper = Some(opened);

        Some(true)
    }

    fn sample_strokes_under(&mut self, opened: &mut OpenStrokeEyedropper, point: RegionPoint) {
        let Some(area) = self.entry.screen.shown_areas().iter().find(|area| area.content.contains(point)) else {
            return;
        };
        let Some(view_id) = area.bound_view else {
            if let Some(display) = drawn_colour_at(area.drawn_items(), point) {
                opened.sampled.sample(linear_color_of(display));
            }

            return;
        };

        if opened.seen_view.as_ref().is_none_or(|(seen, _)| *seen != view_id) {
            let mut captured = None;

            self.melyth.with_session(view_id, |view, session| captured = view.capture_frame(session).ok());
            opened.seen_view = captured.map(|frame| (view_id, frame));
        }

        let pixel = self.gizmo_pixel_of(view_id, point);
        let seen = opened.seen_view.as_ref().zip(pixel);

        if let Some(color) = seen.and_then(|((_, frame), pixel)| frame_color_at(frame, (pixel.x, pixel.y))) {
            opened.sampled.sample(color);
        }
    }

    pub(super) fn responded_stroke_eyedropper(&mut self, event: &RegionEvent) -> bool {
        let Some(mut opened) = self.dialogs.stroke_eyedropper.take() else { return false };

        match event {
            RegionEvent::PointerMoved { point, .. } => {
                self.sample_strokes_under(&mut opened, *point);
                self.dialogs.stroke_eyedropper = Some(opened);
            }
            RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, point, modifiers } => {
                self.sample_strokes_under(&mut opened, *point);
                self.finished_stroke_eyedropper(&opened, *modifiers);
            }
            RegionEvent::KeyPressed { key, modifiers } if matches!(key.as_str(), "return" | "kp_enter") => {
                self.finished_stroke_eyedropper(&opened, *modifiers);
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {}
            RegionEvent::KeyPressed { key, .. } if key == "escape" => {}
            _ => self.dialogs.stroke_eyedropper = Some(opened),
        }

        true
    }

    fn finished_stroke_eyedropper(&mut self, opened: &OpenStrokeEyedropper, modifiers: KeyModifiers) {
        let holds_control = modifiers.control || modifiers.command;
        let Some(action) = opened.sampled.action(sampled_colors_for(holds_control, modifiers.shift)) else { return };

        let operator = OperatorId::UI_EYEDROPPER_GREASE_PENCIL_COLOR;

        if let Some(Err(refusal)) = self.melyth.engine.session().perform_sampled_operation(operator, action) {
            self.entry.hosts.info_log.record(InfoReportKind::Error, &refusal.to_string());
        }

        self.melyth.note_unpublished_change();
        self.refreshed_areas();
    }

    pub(super) fn stroke_eyedropper_hints(&self) -> Option<Vec<StatusHint>> {
        self.dialogs.stroke_eyedropper.as_ref()?;

        Some(vec![
            StatusHint::from_pair("click:left", "Stroke"),
            StatusHint::from_pair("shift", "Fill"),
            StatusHint::from_pair("ctrl shift", "Stroke and Fill"),
            StatusHint::from_pair("click:right", "Cancel"),
        ])
    }
}
