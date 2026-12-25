use super::*;
use melyth_engine_session::radial_control::RadialControlTarget;
use melyth_interface::hit_path::region_event::LogicalPointerButton;
use melyth_interface::text_editors::info_log::InfoReportKind;
use melyth_interface::window_bars::status_bar_snapshot::StatusHint;
use melyth_interface_orchestrator::interpolation_drag::InterpolationDrag;
use melyth_interface_orchestrator::shape_edit::{ShapeEdit, ShapeTransform};

impl InterfaceSession {
    fn changed_shape(&mut self, view_id: u32, change: impl FnOnce(&mut ShapeEdit)) {
        if let Some(edit) = self.melyth.views.get_mut(&view_id).and_then(|view| view.shape_edit.as_mut()) {
            change(edit);
        }
    }

    fn cancelled_shape(&mut self, view_id: u32) {
        self.melyth.with_session(view_id, |view, _| view.shape_edit = None);
    }

    fn confirmed_shape(&mut self, view_id: u32) {
        self.melyth.with_session(view_id, |view, session| {
            view.confirm_shape_edit(session);
        });
        self.melyth.note_unpublished_change();
    }

    fn began_shape_brush_radial(&mut self, view_id: u32, target: RadialControlTarget, pixel: Vec2) {
        let gesture = self.next_gizmo_gesture;

        self.next_gizmo_gesture += 1;
        self.melyth.with_session(view_id, |view, session| {
            view.begin_brush_radial(session, target, pixel, gesture);
        });
    }

    pub(super) fn responded_shape_edit(&mut self, view_id: u32, event: &RegionEvent, pixel: Vec2) -> bool {
        match event {
            RegionEvent::PointerMoved { point, modifiers } => {
                let moved = self.gizmo_pixel_of(view_id, *point).unwrap_or(pixel);

                self.changed_shape(view_id, |edit| edit.move_to(moved, modifiers.shift, modifiers.option));
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, point, .. } => {
                let pressed = self.gizmo_pixel_of(view_id, *point).unwrap_or(pixel);

                self.changed_shape(view_id, |edit| edit.press(pressed));
            }
            RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, .. } => {
                self.changed_shape(view_id, ShapeEdit::release);
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Middle, .. } => self.confirmed_shape(view_id),
            RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                let mut stepped_back = false;

                self.changed_shape(view_id, |edit| stepped_back = edit.step_back());

                if !stepped_back {
                    self.cancelled_shape(view_id);
                }
            }
            RegionEvent::KeyPressed { key, modifiers } => match key.to_ascii_lowercase().as_str() {
                "escape" | "q" => self.cancelled_shape(view_id),
                "return" | "kp_enter" => self.confirmed_shape(view_id),
                "up" => self.changed_shape(view_id, |edit| edit.change_subdivision(true)),
                "down" => self.changed_shape(view_id, |edit| edit.change_subdivision(false)),
                "e" => self.changed_shape(view_id, |edit| edit.extrude(pixel)),
                "g" => self.changed_shape(view_id, |edit| edit.transform(ShapeTransform::Move, pixel)),
                "r" => self.changed_shape(view_id, |edit| edit.transform(ShapeTransform::Rotate, pixel)),
                "s" => self.changed_shape(view_id, |edit| edit.transform(ShapeTransform::Scale, pixel)),
                "f" => {
                    let target =
                        if modifiers.shift { RadialControlTarget::Strength } else { RadialControlTarget::Size };

                    self.began_shape_brush_radial(view_id, target, pixel);
                }
                _ => {}
            },
            _ => return false,
        }

        true
    }

    fn shown_interpolation(&mut self, view_id: u32, change: impl FnOnce(&mut InterpolationDrag) -> bool) {
        let mut shown = Ok(());

        self.melyth.with_session(view_id, |view, session| {
            if view.interpolation_drag.as_mut().is_some_and(change) {
                shown = view.show_interpolation(session);
            }
        });

        if let Err(refusal) = shown {
            self.entry.hosts.info_log.record(InfoReportKind::Error, &refusal.to_string());
        }

        self.melyth.note_unpublished_change();
    }

    fn cancelled_interpolation(&mut self, view_id: u32) {
        self.melyth.with_session(view_id, |view, session| view.cancel_interpolation_drag(session));
        self.melyth.note_unpublished_change();
    }

    fn confirmed_interpolation(&mut self, view_id: u32) {
        self.melyth.with_session(view_id, |view, _| view.interpolation_drag = None);
    }

    pub(super) fn responded_interpolation(&mut self, view_id: u32, event: &RegionEvent) -> bool {
        match event {
            RegionEvent::PointerMoved { point, .. } => {
                let Some(pixel) = self.gizmo_pixel_of(view_id, *point) else { return true };
                let Some(width) = self.melyth.views.get(&view_id).map(|view| view.view_projection().width_pixels)
                else {
                    return true;
                };

                self.shown_interpolation(view_id, |drag| drag.move_to(pixel.x, width));
            }
            RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, .. }
            | RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => {
                self.confirmed_interpolation(view_id);
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                self.cancelled_interpolation(view_id);
            }
            RegionEvent::Scrolled { delta_y_points, .. } | RegionEvent::ModifiedScroll { delta_y_points, .. } => {
                if *delta_y_points != 0.0 {
                    self.shown_interpolation(view_id, |drag| {
                        drag.turn_wheel(*delta_y_points > 0.0);

                        true
                    });
                }
            }
            RegionEvent::KeyPressed { key, .. } => match key.to_ascii_lowercase().as_str() {
                "escape" => self.cancelled_interpolation(view_id),
                "return" | "kp_enter" => self.confirmed_interpolation(view_id),
                "backspace" => self.shown_interpolation(view_id, |drag| {
                    drag.erase_character();

                    true
                }),
                typed => {
                    let mut characters = typed.chars();

                    if let (Some(character), None) = (characters.next(), characters.next()) {
                        self.shown_interpolation(view_id, |drag| drag.type_character(character));
                    }
                }
            },
            _ => return false,
        }

        true
    }

    pub(super) fn stroke_tool_hints(&self) -> Option<Vec<StatusHint>> {
        if let Some(drag) = self.melyth.views.values().find_map(|view| view.interpolation_drag.as_ref()) {
            return Some(vec![
                StatusHint::from_pair("move", &drag.status_text()),
                StatusHint::from_pair("click:left", "Confirm"),
                StatusHint::from_pair("click:right", "Cancel"),
            ]);
        }

        let edit = self.melyth.views.values().find_map(|view| view.shape_edit.as_ref())?;
        let mut hints = vec![
            StatusHint::from_pair("return", "Confirm"),
            StatusHint::from_pair("escape", "Cancel"),
            StatusHint::from_pair("shift", "Align"),
            StatusHint::from_pair("up", &format!("Subdivisions ({})", edit.subdivision())),
        ];

        if edit.has_one_segment() {
            hints.push(StatusHint::from_pair("option", "Center"));
        }

        if edit.shape().extrudes() {
            hints.push(StatusHint::from_pair("e", "Extrude"));
        }

        hints.extend([
            StatusHint::from_pair("g", "Grab"),
            StatusHint::from_pair("r", "Rotate"),
            StatusHint::from_pair("s", "Scale"),
            StatusHint::from_pair("f", "Brush Size"),
        ]);

        Some(hints)
    }
}
