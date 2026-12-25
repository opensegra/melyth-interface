use melyth_actions::keymap::shortcut::ModifierFlags;
use melyth_interface_orchestrator::ffi_view::view_operator_variants::PAN_STEP_PIXELS;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_screen_values::navigation_drag::NavigationDrag;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportDrag {
    pub area_id: i64,
    pub drag: NavigationDrag,
    pub from: RegionPoint,
}

pub fn modifier_flags_of(modifiers: KeyModifiers) -> ModifierFlags {
    let mut flags = ModifierFlags::NONE;

    if modifiers.shift {
        flags = flags.union(ModifierFlags::SHIFT);
    }
    if modifiers.control {
        flags = flags.union(ModifierFlags::CONTROL);
    }
    if modifiers.option {
        flags = flags.union(ModifierFlags::OPTION);
    }
    if modifiers.command {
        flags = flags.union(ModifierFlags::COMMAND);
    }
    if modifiers.numeric_pad {
        flags = flags.union(ModifierFlags::NUMERIC_PAD);
    }

    flags
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MiddleEmulation {
    Off,
    Option,
    Command,
}

impl MiddleEmulation {
    pub fn held_in(self, modifiers: KeyModifiers) -> bool {
        match self {
            Self::Off => false,
            Self::Option => modifiers.option,
            Self::Command => modifiers.command,
        }
    }

    pub fn without_its_modifier(self, modifiers: KeyModifiers) -> KeyModifiers {
        match self {
            Self::Off => modifiers,
            Self::Option => KeyModifiers { option: false, ..modifiers },
            Self::Command => KeyModifiers { command: false, ..modifiers },
        }
    }
}

pub fn navigation_started(
    event: &RegionEvent,
    areas: &[(i64, PointRect)],
    emulation: MiddleEmulation,
) -> Option<ViewportDrag> {
    let RegionEvent::PointerPressed { point, button, modifiers, .. } = event else {
        return None;
    };

    let by_middle = *button == LogicalPointerButton::Middle;
    let emulated = *button == LogicalPointerButton::Primary && emulation.held_in(*modifiers);

    if !by_middle && !emulated {
        return None;
    }

    let (area_id, _) = areas.iter().find(|(_, content)| content.contains(*point))?;
    let held = if emulated { emulation.without_its_modifier(*modifiers) } else { *modifiers };
    let drag = NavigationDrag::holding(modifier_flags_of(held), true, false);

    if drag == NavigationDrag::AxisTurn {
        return None;
    }

    Some(ViewportDrag { area_id: *area_id, drag, from: *point })
}

pub const TRACKPAD_ZOOM_PER_POINT: f32 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ViewportScroll {
    Orbit { by_x: f32, by_y: f32 },
    Pan { by_x: f32, by_y: f32 },
    Zoom { factor: f32 },
    ZoomStep { steps_in: i32 },
    PanStep { by_x_pixels: f32, by_y_pixels: f32 },
}

pub fn viewport_scroll(
    modifiers: KeyModifiers,
    delta_x_points: f32,
    delta_y_points: f32,
    precise: bool,
    inverted: bool,
) -> Option<ViewportScroll> {
    let held = modifier_flags_of(modifiers);
    let zooming = held.contains(ModifierFlags::COMMAND) || held.contains(ModifierFlags::CONTROL);

    if precise {
        let sign = if inverted { 1.0 } else { -1.0 };
        let (by_x, by_y) = (delta_x_points * sign, delta_y_points * sign);

        if zooming {
            return Some(ViewportScroll::Zoom { factor: (-by_y * TRACKPAD_ZOOM_PER_POINT).exp() });
        }

        return Some(ViewportScroll::Orbit { by_x, by_y });
    }

    if !held.subtracting(ModifierFlags::NONE).is_empty() {
        return None;
    }
    if delta_y_points != 0.0 {
        return Some(ViewportScroll::ZoomStep { steps_in: if delta_y_points > 0.0 { 1 } else { -1 } });
    }
    if delta_x_points != 0.0 {
        let by_x_pixels = if delta_x_points > 0.0 { -PAN_STEP_PIXELS.x } else { PAN_STEP_PIXELS.x };

        return Some(ViewportScroll::PanStep { by_x_pixels, by_y_pixels: 0.0 });
    }

    None
}

pub fn area_under(point: RegionPoint, areas: &[(i64, PointRect)]) -> Option<(i64, PointRect)> {
    areas.iter().find(|(_, content)| content.contains(point)).copied()
}

pub fn viewport_reach(
    region: &RegionEvent,
    areas: &[(i64, PointRect)],
    dragged: Option<i64>,
) -> Option<(Vec<i64>, Option<i64>)> {
    let point = match region {
        RegionEvent::PointerMoved { point, .. }
        | RegionEvent::PointerPressed { point, .. }
        | RegionEvent::PointerReleased { point, .. }
        | RegionEvent::Scrolled { point, .. }
        | RegionEvent::ModifiedScroll { point, .. }
        | RegionEvent::Magnified { point, .. } => *point,
        _ => return None,
    };
    let reached = area_under(point, areas).map(|(area_id, _)| area_id);
    let held = match region {
        RegionEvent::PointerPressed { .. } => reached,
        RegionEvent::PointerReleased { .. } => None,
        _ => dragged,
    };
    let mut tagged: Vec<i64> = reached.into_iter().chain(held).chain(dragged).collect();

    tagged.sort_unstable();
    tagged.dedup();

    Some((tagged, held))
}

pub fn pixel_in_area(point: RegionPoint, content: PointRect, pixels_per_point: f32) -> (f32, f32) {
    ((point.x - content.x) * pixels_per_point, (point.y - content.y) * pixels_per_point)
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: PointRect = PointRect { x: 10.0, y: 20.0, width: 100.0, height: 80.0 };

    fn pressed(x: f32, y: f32, button: LogicalPointerButton, modifiers: KeyModifiers) -> RegionEvent {
        RegionEvent::PointerPressed { point: RegionPoint { x, y }, button, modifiers, clicks: 1 }
    }

    #[test]
    fn a_middle_press_in_a_viewport_starts_an_orbit() {
        let started = navigation_started(
            &pressed(50.0, 50.0, LogicalPointerButton::Middle, KeyModifiers::default()),
            &[(1, AREA)],
            MiddleEmulation::Off,
        );

        assert_eq!(started.map(|drag| drag.drag), Some(NavigationDrag::Orbit));
    }

    #[test]
    fn a_left_press_starts_no_navigation() {
        assert_eq!(
            navigation_started(
                &pressed(50.0, 50.0, LogicalPointerButton::Primary, KeyModifiers::default()),
                &[(1, AREA)],
                MiddleEmulation::Option,
            ),
            None
        );
    }

    #[test]
    fn option_and_a_left_press_stand_in_for_the_middle_button_only_when_the_preference_emulates_it() {
        let held = KeyModifiers { option: true, ..KeyModifiers::default() };
        let press = pressed(50.0, 50.0, LogicalPointerButton::Primary, held);

        let emulated = navigation_started(&press, &[(1, AREA)], MiddleEmulation::Option);
        let by_default = navigation_started(&press, &[(1, AREA)], MiddleEmulation::Off);

        assert_eq!(emulated.map(|drag| drag.drag), Some(NavigationDrag::Orbit));
        assert_eq!(by_default, None, "the reference emulates no middle button unless the preference is on");
    }

    #[test]
    fn option_and_a_middle_press_leave_the_view_to_its_click_and_drag_rows() {
        let held = KeyModifiers { option: true, ..KeyModifiers::default() };
        let press = pressed(50.0, 50.0, LogicalPointerButton::Middle, held);

        assert_eq!(navigation_started(&press, &[(1, AREA)], MiddleEmulation::Off), None);
    }

    #[test]
    fn a_two_finger_drag_orbits_the_view() {
        assert_eq!(
            viewport_scroll(KeyModifiers::default(), 3.0, 4.0, true, false),
            Some(ViewportScroll::Orbit { by_x: -3.0, by_y: -4.0 })
        );
    }

    #[test]
    fn a_held_command_turns_a_two_finger_drag_into_a_zoom() {
        let held = KeyModifiers { command: true, ..KeyModifiers::default() };
        let scrolled = viewport_scroll(held, 0.0, 10.0, true, false);

        assert!(matches!(scrolled, Some(ViewportScroll::Zoom { factor }) if factor > 1.0));
    }

    #[test]
    fn a_wheel_to_the_right_pans_right_by_the_reference_thirty_two_pixels() {
        assert_eq!(
            viewport_scroll(KeyModifiers::default(), 1.0, 0.0, false, false),
            Some(ViewportScroll::PanStep { by_x_pixels: -32.0, by_y_pixels: 0.0 })
        );
        assert_eq!(
            viewport_scroll(KeyModifiers::default(), -1.0, 0.0, false, false),
            Some(ViewportScroll::PanStep { by_x_pixels: 32.0, by_y_pixels: 0.0 })
        );
    }

    #[test]
    fn a_wheel_notch_steps_the_zoom() {
        assert_eq!(
            viewport_scroll(KeyModifiers::default(), 0.0, 3.0, false, false),
            Some(ViewportScroll::ZoomStep { steps_in: 1 })
        );
    }

    #[test]
    fn a_middle_press_outside_every_viewport_starts_nothing() {
        assert_eq!(
            navigation_started(
                &pressed(500.0, 500.0, LogicalPointerButton::Middle, KeyModifiers::default()),
                &[(1, AREA)],
                MiddleEmulation::Off,
            ),
            None
        );
    }

    #[test]
    fn a_point_becomes_a_pixel_inside_its_area() {
        assert_eq!(pixel_in_area(RegionPoint { x: 20.0, y: 40.0 }, AREA, 2.0), (20.0, 40.0));
    }
}

#[cfg(test)]
mod viewport_reach_tests {
    use super::*;

    const AREA: PointRect = PointRect { x: 0.0, y: 0.0, width: 100.0, height: 100.0 };

    fn moved(x: f32, y: f32) -> RegionEvent {
        RegionEvent::PointerMoved { point: RegionPoint { x, y }, modifiers: KeyModifiers::default() }
    }

    fn pressed_at(x: f32, y: f32) -> RegionEvent {
        RegionEvent::PointerPressed {
            point: RegionPoint { x, y },
            button: LogicalPointerButton::Primary,
            modifiers: KeyModifiers::default(),
            clicks: 1,
        }
    }

    fn released_at(x: f32, y: f32) -> RegionEvent {
        RegionEvent::PointerReleased {
            point: RegionPoint { x, y },
            button: LogicalPointerButton::Primary,
            modifiers: KeyModifiers::default(),
        }
    }

    #[test]
    fn a_move_outside_every_viewport_tags_none() {
        assert_eq!(viewport_reach(&moved(500.0, 500.0), &[(1, AREA)], None), Some((Vec::new(), None)));
    }

    #[test]
    fn a_move_inside_a_viewport_tags_it() {
        assert_eq!(viewport_reach(&moved(50.0, 50.0), &[(1, AREA)], None), Some((vec![1], None)));
    }

    #[test]
    fn a_drag_that_leaves_the_viewport_keeps_tagging_it() {
        let (_, dragged) = viewport_reach(&pressed_at(50.0, 50.0), &[(1, AREA)], None).unwrap_or_default();

        assert_eq!(dragged, Some(1));
        assert_eq!(viewport_reach(&moved(500.0, 500.0), &[(1, AREA)], dragged), Some((vec![1], Some(1))));
        assert_eq!(viewport_reach(&released_at(500.0, 500.0), &[(1, AREA)], dragged), Some((vec![1], None)));
    }

    #[test]
    fn a_key_press_is_not_a_pointer_reach() {
        let typed = RegionEvent::KeyPressed { key: "A".to_owned(), modifiers: KeyModifiers::default() };

        assert_eq!(viewport_reach(&typed, &[(1, AREA)], None), None);
    }
}
