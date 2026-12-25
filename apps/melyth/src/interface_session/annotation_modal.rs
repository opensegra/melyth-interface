use super::*;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::hit_path::region_event::LogicalPointerButton;
use melyth_interface::preferences_editor::preferences_values::rooted_preference_path;
use melyth_interface::view_state::annotate_options::{
    ANNOTATE_PREFERENCES, ERASER_RADIUS_KEY, ERASER_RADIUS_PREFERENCE, annotate_setting_of,
};
use melyth_interface::window_bars::status_bar_snapshot::StatusHint;
use melyth_interface_orchestrator::annotation_gesture::{AnnotateKeys, AnnotationGesture};

fn annotate_keys(modifiers: KeyModifiers) -> AnnotateKeys {
    AnnotateKeys {
        flips_stabilizer: modifiers.shift,
        keeps_axis: modifiers.control || modifiers.command || modifiers.option,
    }
}

impl InterfaceSession {
    fn annotation_in(&mut self, view_id: u32) -> Option<&mut AnnotationGesture> {
        self.melyth.views.get_mut(&view_id)?.annotation.as_mut()
    }

    pub(super) fn adopted_annotate_preferences<'path>(&mut self, changed: impl Iterator<Item = &'path str>) {
        let changed: Vec<String> = changed.map(rooted_preference_path).collect();

        for (path, key) in &ANNOTATE_PREFERENCES {
            if !changed.contains(&rooted_preference_path(path)) {
                continue;
            }
            if let Some(setting) = annotate_setting_of(&self.shown_preference(path)) {
                self.melyth.active_tool.change(key, setting);
            }
        }
    }

    fn kept_eraser_radius(&mut self, view_id: u32) {
        let Some(gesture) = self.annotation_in(view_id).filter(|gesture| gesture.erases()) else { return };
        let radius = ShownValue::Whole(gesture.eraser_radius_pixels().round() as i64);

        self.preferences_state.window.values.insert(rooted_preference_path(ERASER_RADIUS_PREFERENCE), radius);
    }

    fn finished_annotation(&mut self, view_id: u32) {
        self.kept_eraser_radius(view_id);
        self.melyth.with_session(view_id, |view, session| {
            view.finish_annotation(session);
        });
        self.melyth.note_unpublished_change();
    }

    fn resized_annotation_eraser(&mut self, view_id: u32, grows: bool) {
        let Some(gesture) = self.annotation_in(view_id).filter(|gesture| gesture.erases()) else { return };

        gesture.change_eraser_radius(grows);

        let radius = gesture.eraser_radius_pixels().round() as i64;

        self.melyth.active_tool.change(ERASER_RADIUS_KEY, ShownValue::Whole(radius));
    }

    pub(super) fn responded_annotation(&mut self, view_id: u32, event: &RegionEvent) -> bool {
        match event {
            RegionEvent::PointerMoved { point, modifiers } => {
                let moved = self.gizmo_pixel_of(view_id, *point);

                if let (Some(pixel), Some(gesture)) = (moved, self.annotation_in(view_id)) {
                    gesture.move_to(pixel, annotate_keys(*modifiers));
                }
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Middle, .. } => return false,
            RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, point, modifiers, .. } => {
                let pressed = self.gizmo_pixel_of(view_id, *point);

                if let (Some(pixel), Some(gesture)) = (pressed, self.annotation_in(view_id)) {
                    gesture.move_to(pixel, annotate_keys(*modifiers));
                    gesture.add_corner();
                }
            }
            RegionEvent::PointerReleased { .. } => {
                if self.annotation_in(view_id).is_some_and(|gesture| !gesture.is_polygon()) {
                    self.finished_annotation(view_id);
                }
            }
            RegionEvent::Scrolled { delta_y_points, .. } | RegionEvent::ModifiedScroll { delta_y_points, .. }
                if self.annotation_in(view_id).is_some_and(|gesture| gesture.erases()) =>
            {
                if *delta_y_points != 0.0 {
                    self.resized_annotation_eraser(view_id, *delta_y_points < 0.0);
                }
            }
            RegionEvent::KeyPressed { key, .. } => match key.to_ascii_lowercase().as_str() {
                "return" | "kp_enter" | "escape" | "space" | " " | "e" => self.finished_annotation(view_id),
                "+" | "kp_add" => self.resized_annotation_eraser(view_id, true),
                "-" | "kp_subtract" => self.resized_annotation_eraser(view_id, false),
                _ => {}
            },
            _ => return false,
        }

        true
    }

    pub(super) fn annotation_hints(&self) -> Option<Vec<StatusHint>> {
        let gesture = self.melyth.views.values().find_map(|view| view.annotation.as_ref())?;

        if gesture.erases() {
            return Some(vec![
                StatusHint::from_pair("click:left", "Erase"),
                StatusHint::from_pair("scroll", &format!("Radius ({} px)", gesture.eraser_radius_pixels())),
            ]);
        }

        let mut hints = Vec::new();

        if gesture.is_polygon() {
            hints.extend([
                StatusHint::from_pair("click:left", "Place Point"),
                StatusHint::from_pair("return", "Confirm"),
            ]);
        }

        hints.push(StatusHint::from_pair("option", "Keep Axis"));

        Some(hints)
    }
}
