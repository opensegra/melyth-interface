use super::*;
use melyth_hosting::ffi_screen::dropped_asset::{dropped_asset_in_area, dropped_asset_on_property};
use melyth_hosting::ffi_screen::melyth_screen_pointer_keys::{
    PointerRowEvent, pointer_operations_of, smart_zoom_operation_of, wheel_operation_of,
};
use melyth_interface::hit_path::drag_payload::DragPayload;
use melyth_interface::hit_path::region_event::LogicalPointerButton;
use melyth_interface::screen::melyth_screen_operator::OperatorEventOutcome;
use melyth_interface::screen::melyth_screen_pointer_keys::{PRESS_VALUE, drag_direction_of};

impl InterfaceSession {
    pub fn carry_drag(&mut self, payload: DragPayload, from: PointRect) {
        if let Some(screen) = self.entry.screen.shown_screen_mut() {
            screen.carry_drag(payload, from);
        }
    }

    pub fn carried_drag_over(&self) -> Option<PointRect> {
        self.entry.screen.shown_screen().and_then(|screen| screen.carried_drag()).and_then(|carried| carried.over)
    }

    pub(super) fn followed_carried_drag(&mut self, event: &RegionEvent) -> bool {
        if self.entry.screen.shown_screen().is_none_or(|screen| screen.carried_drag().is_none()) {
            return false;
        }

        match event {
            RegionEvent::PointerMoved { point, .. } => {
                let over = drop_target_at(&self.entry.screen, *point).map(|target| target.rect);
                let Some(screen) = self.entry.screen.shown_screen_mut() else { return false };

                screen.carry_drag_over(over)
            }
            RegionEvent::PointerReleased { point, .. } => self.released_carried_drag(*point),
            RegionEvent::PointerLeft => {
                let Some(screen) = self.entry.screen.shown_screen_mut() else { return false };

                screen.take_carried_drag().is_some()
            }
            _ => false,
        }
    }

    pub(super) fn released_carried_drag(&mut self, point: RegionPoint) -> bool {
        let target = drop_target_at(&self.entry.screen, point);
        let Some(screen) = self.entry.screen.shown_screen_mut() else { return false };
        let Some(carried) = screen.take_carried_drag() else { return false };

        let property_path = target.and_then(|target| target.property_path);
        let dropped = match (&carried.payload, property_path) {
            (DragPayload::Named(name), Some(path)) => dropped_on_property(&mut self.melyth, &path, name),
            (DragPayload::Named(name), None) => drop_node_asset(&mut self.melyth, &mut self.entry, point, name),
            (DragPayload::Asset(asset), Some(path)) => dropped_asset_on_property(&mut self.melyth, &path, asset),
            (DragPayload::Asset(asset), None) => {
                dropped_asset_in_area(&mut self.melyth, &mut self.entry, point, self.pixels_per_point, asset)
            }
        };

        if dropped {
            self.refreshed_areas();
        }

        true
    }

    pub(super) fn ran_side_button(&mut self, event: &RegionEvent) -> Option<bool> {
        let (point, button, modifiers, pressed) = match event {
            RegionEvent::PointerPressed { point, button, modifiers, .. } => (*point, *button, *modifiers, true),
            RegionEvent::PointerReleased { point, button, modifiers } => (*point, *button, *modifiers, false),
            _ => return None,
        };

        if !matches!(button, LogicalPointerButton::Back | LogicalPointerButton::Forward) {
            return None;
        }

        let family = self.family_at(point).filter(|_| pressed && self.entry.screen.passes_through_at(point));
        let event = PointerRowEvent::of(PRESS_VALUE);

        Some(family.is_some_and(|family| self.ran_pointer_binding(button, family, event, modifiers, point, false)))
    }

    pub(super) fn ran_pointer_event(&mut self, event: &RegionEvent) -> bool {
        match event {
            RegionEvent::PointerPressed { point, button, modifiers, clicks } => {
                if let Some(operation) = self.waiting_region_operation.take() {
                    if *button == LogicalPointerButton::Primary {
                        match &operation {
                            PressedOperation::NodeTool(tool) => self.ran_node_tool_at(tool, Some(*point)),
                            _ => self.began_region_gesture_at(&operation, *point, *point, *modifiers),
                        };
                    }

                    return true;
                }

                if *button == LogicalPointerButton::Primary
                    && !modifiers.option
                    && self.began_gizmo_drag(*point, *modifiers)
                {
                    return true;
                }

                self.began_gesture(*point, *button, *modifiers, *clicks)
            }
            RegionEvent::PointerMoved { point, modifiers } => {
                if self.dragged_gizmo(*point, *modifiers) || self.followed_region_gesture(*point) {
                    return true;
                }

                self.hovered_gizmo(*point, *modifiers);

                self.dragged_gesture(*point)
            }
            RegionEvent::PointerReleased { point, .. } => {
                if self.released_gizmo() || self.released_region_gesture() {
                    return true;
                }

                self.released_gesture(*point)
            }
            RegionEvent::PointerLeft => {
                self.gesture = None;
                self.region_gesture = None;

                false
            }
            _ => false,
        }
    }

    pub(super) fn gizmo_pixel_of(&self, view: u32, point: RegionPoint) -> Option<Vec2> {
        let area = self.entry.screen.shown_areas().iter().find(|area| area.bound_view == Some(view))?;

        Some(Vec2::new(
            (point.x - area.content.x) * self.pixels_per_point,
            (point.y - area.content.y) * self.pixels_per_point,
        ))
    }

    pub(super) fn hovered_pointer_place(&self, hovered: Option<i64>, modifiers: KeyModifiers) -> Option<PointerPlace> {
        let screen = &self.entry.screen;
        let placed = |point| pointer_place_of(screen, point, self.pixels_per_point, false, modifiers);

        self.last_pointer_point.and_then(placed).or_else(|| {
            let area = screen.every_shown_area().find(|area| Some(area.id) == hovered)?;

            placed(RegionPoint {
                x: area.content.x + area.content.width * 0.5,
                y: area.content.y + area.content.height * 0.5,
            })
        })
    }

    pub(super) fn began_gizmo_drag(&mut self, point: RegionPoint, modifiers: KeyModifiers) -> bool {
        let Some(place) = pointer_place_of(&self.entry.screen, point, self.pixels_per_point, false, modifiers) else {
            return false;
        };

        let pixel = Vec2::new(place.pixel.0 as f32, place.pixel.1 as f32);
        let reach_pixels = GIZMO_REACH_POINTS * self.pixels_per_point;
        let gesture = self.next_gizmo_gesture;
        let mut began = false;

        self.melyth.with_session(place.view, |view, session| {
            began = view.begin_gizmo_drag(session, pixel, reach_pixels, gesture);
        });

        if !began {
            return false;
        }

        self.next_gizmo_gesture += 1;
        self.gizmo_drag = Some(place.view);
        self.tag_views_changed_by(Some(place.view));

        true
    }

    pub(super) fn dragged_gizmo(&mut self, point: RegionPoint, modifiers: KeyModifiers) -> bool {
        let Some(view_id) = self.gizmo_drag else {
            return false;
        };

        let pixel = self.gizmo_pixel_of(view_id, point);
        let (snap, precise) = (modifiers.control, modifiers.shift);

        self.melyth.with_session(view_id, |view, session| {
            view.update_transform(session, pixel, snap, precise);
        });
        self.tag_views_changed_by(Some(view_id));
        self.refreshed_areas();

        true
    }

    pub(super) fn released_gizmo(&mut self) -> bool {
        let Some(view_id) = self.gizmo_drag.take() else {
            return false;
        };

        self.melyth.with_session(view_id, |view, session| {
            view.end_transform(session, true);
        });
        self.tag_views_changed_by(Some(view_id));
        self.refreshed_areas();

        true
    }

    pub(super) fn hovered_gizmo(&mut self, point: RegionPoint, modifiers: KeyModifiers) {
        let Some(place) = pointer_place_of(&self.entry.screen, point, self.pixels_per_point, true, modifiers) else {
            return;
        };

        let pixel = Vec2::new(place.pixel.0 as f32, place.pixel.1 as f32);
        let reach_pixels = GIZMO_REACH_POINTS * self.pixels_per_point;
        let mut changed = false;

        self.melyth.with_session(place.view, |view, session| {
            let before = view.hovered_transform_part();

            view.hover_gizmo(session, Some(pixel), reach_pixels);
            changed = view.hovered_transform_part() != before;
        });

        if changed {
            self.tag_views_changed_by(Some(place.view));
        }
    }

    pub(super) fn began_gesture(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        modifiers: KeyModifiers,
        clicks: u8,
    ) -> bool {
        self.gesture = None;
        if !self.entry.screen.passes_through_at(point) {
            return false;
        }

        let Some(family) = self.family_at(point) else {
            return false;
        };

        let held = HostPointerGesture::began(button, family, point, modifiers, clicks);
        let pressed_value = held.pressed_value();
        let mut outcome = OperatorEventOutcome::Unrouted;

        self.gesture = Some(held);

        for event_value in [Some(pressed_value), (pressed_value != PRESS_VALUE).then_some(PRESS_VALUE)] {
            let Some(event) = event_value.map(PointerRowEvent::of).filter(|_| !outcome.taken()) else { continue };
            let pressed = pointer_operation_of(&self.entry.screen, family, button, event, modifier_flags_of(modifiers));

            if let Some(operation) = pressed.filter(RegionGesture::paints_from_press) {
                return self.began_region_gesture_at(&operation, point, point, modifiers);
            }

            outcome = self.pointer_binding_outcome(button, family, event, modifiers, point, false);
        }

        if let Some(held) = &mut self.gesture {
            held.took_press(outcome);
        }

        outcome.taken()
    }

    pub(super) fn dragged_gesture(&mut self, point: RegionPoint) -> bool {
        let Some(held) = &mut self.gesture else {
            return false;
        };

        let (button, family, modifiers, from) = (held.button, held.family, held.modifiers, held.from);
        let Some(event_value) = held.dragged_to(point) else {
            return false;
        };

        let event = PointerRowEvent::dragged(event_value, drag_direction_of(from, point));

        if self.began_region_gesture(button, family, event, modifiers, from, point) {
            return true;
        }

        self.ran_pointer_binding(button, family, event, modifiers, point, true)
    }

    fn began_region_gesture(
        &mut self,
        button: LogicalPointerButton,
        family: AreaFamily,
        event: PointerRowEvent,
        modifiers: KeyModifiers,
        from: RegionPoint,
        to: RegionPoint,
    ) -> bool {
        let held = modifier_flags_of(modifiers);
        let Some(operation) = pointer_operation_of(&self.entry.screen, family, button, event, held) else {
            return false;
        };

        self.began_region_gesture_at(&operation, from, to, modifiers)
    }

    fn began_region_gesture_at(
        &mut self,
        operation: &PressedOperation,
        from: RegionPoint,
        to: RegionPoint,
        modifiers: KeyModifiers,
    ) -> bool {
        let Some(place) = pointer_place_of(&self.entry.screen, from, self.pixels_per_point, true, modifiers) else {
            return false;
        };
        let (Some(from_pixel), Some(to_pixel)) =
            (self.gizmo_pixel_of(place.view, from), self.gizmo_pixel_of(place.view, to))
        else {
            return false;
        };

        self.region_gesture = RegionGesture::began(place.view, operation, from_pixel, to_pixel);

        self.region_gesture.is_some()
    }

    fn followed_region_gesture(&mut self, point: RegionPoint) -> bool {
        let Some(view) = self.region_gesture.as_ref().map(|gesture| gesture.view) else {
            return false;
        };
        let Some(pixel) = self.gizmo_pixel_of(view, point) else {
            return true;
        };

        if let Some(gesture) = &mut self.region_gesture {
            gesture.followed_to(pixel);
        }

        true
    }

    fn released_region_gesture(&mut self) -> bool {
        let Some(gesture) = self.region_gesture.take() else {
            return false;
        };

        self.gesture = None;

        if applied_region_gesture(&mut self.melyth, &gesture) {
            self.tag_views_changed_by(None);
            self.refreshed_areas();
        }

        true
    }

    pub(super) fn released_gesture(&mut self, point: RegionPoint) -> bool {
        let Some(held) = self.gesture.take() else {
            return false;
        };
        let Some(event_value) = held.released_value() else {
            return false;
        };

        let event = PointerRowEvent::of(event_value);

        self.ran_pointer_binding(held.button, held.family, event, held.modifiers, held.from, point != held.from)
    }

    pub fn ran_wheel_binding(&mut self, event: &RegionEvent) -> bool {
        let (point, deltas, modifiers) = match event {
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => {
                (*point, (*delta_x_points, *delta_y_points), KeyModifiers::default())
            }
            RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers } => {
                (*point, (*delta_x_points, *delta_y_points), *modifiers)
            }
            _ => return false,
        };
        let Some(family) = self.family_at(point) else { return false };

        let held = modifier_flags_of(modifiers);
        let Some(operation) = wheel_operation_of(&self.entry.screen, family, deltas, held) else {
            return false;
        };

        let place = pointer_place_of(&self.entry.screen, point, self.pixels_per_point, false, modifiers);

        self.run_operator_at(&operation, place)
    }

    pub fn ran_smart_zoom_binding(&mut self, point: RegionPoint, modifiers: KeyModifiers) -> bool {
        if !self.entry.screen.passes_through_at(point) {
            return false;
        }
        let Some(family) = self.family_at(point) else { return false };

        let held = modifier_flags_of(modifiers);
        let Some(operation) = smart_zoom_operation_of(&self.entry.screen, family, held) else {
            return false;
        };

        let place = pointer_place_of(&self.entry.screen, point, self.pixels_per_point, false, modifiers);

        self.run_operator_at(&operation, place)
    }

    pub(super) fn family_at(&self, point: RegionPoint) -> Option<AreaFamily> {
        self.entry
            .screen
            .shown_areas()
            .iter()
            .find(|area| area.content.contains(point))
            .map(|area| area.region().family())
    }

    pub(super) fn ran_pointer_binding(
        &mut self,
        button: LogicalPointerButton,
        family: AreaFamily,
        event: PointerRowEvent,
        modifiers: KeyModifiers,
        point: RegionPoint,
        has_motion: bool,
    ) -> bool {
        self.pointer_binding_outcome(button, family, event, modifiers, point, has_motion).taken()
    }

    fn pointer_binding_outcome(
        &mut self,
        button: LogicalPointerButton,
        family: AreaFamily,
        event: PointerRowEvent,
        modifiers: KeyModifiers,
        point: RegionPoint,
        has_motion: bool,
    ) -> OperatorEventOutcome {
        let held = modifier_flags_of(modifiers);
        let place = pointer_place_of(&self.entry.screen, point, self.pixels_per_point, has_motion, modifiers);
        let mut outcome = OperatorEventOutcome::Unrouted;

        for operation in pointer_operations_of(&self.entry.screen, family, button, event, held) {
            if let PressedOperation::Menu { menu } = &operation
                && self.open_menu_at_pointer(menu, point)
            {
                return OperatorEventOutcome::Finished;
            }

            let ran = self.operator_outcome_at(&operation, place);

            if ran.taken() {
                outcome = ran;
            }
            if ran != OperatorEventOutcome::PassedThrough {
                break;
            }
        }

        outcome
    }
}
