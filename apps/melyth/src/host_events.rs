use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};

pub const SHIFT_FLAG: usize = 1 << 17;
pub const CONTROL_FLAG: usize = 1 << 18;
pub const OPTION_FLAG: usize = 1 << 19;
pub const COMMAND_FLAG: usize = 1 << 20;

pub fn modifiers_of(flags: usize) -> KeyModifiers {
    KeyModifiers {
        shift: flags & SHIFT_FLAG != 0,
        control: flags & CONTROL_FLAG != 0,
        option: flags & OPTION_FLAG != 0,
        command: flags & COMMAND_FLAG != 0,
        numeric_pad: false,
    }
}

pub fn point_in_window(x_points: f64, y_points: f64, height_points: f64) -> RegionPoint {
    RegionPoint { x: x_points as f32, y: (height_points - y_points) as f32 }
}

pub fn button_of(number: isize) -> LogicalPointerButton {
    match number {
        1 => LogicalPointerButton::Secondary,
        2 => LogicalPointerButton::Middle,
        3 => LogicalPointerButton::Back,
        4 => LogicalPointerButton::Forward,
        _ => LogicalPointerButton::Primary,
    }
}

pub fn pressed(point: RegionPoint, number: isize, flags: usize, clicks: u8) -> RegionEvent {
    RegionEvent::PointerPressed { point, button: button_of(number), modifiers: modifiers_of(flags), clicks }
}

pub fn released(point: RegionPoint, number: isize, flags: usize) -> RegionEvent {
    RegionEvent::PointerReleased { point, button: button_of(number), modifiers: modifiers_of(flags) }
}

pub fn moved(point: RegionPoint, flags: usize) -> RegionEvent {
    RegionEvent::PointerMoved { point, modifiers: modifiers_of(flags) }
}

pub struct ScrollDirection {
    pub precise: bool,
    pub inverted: bool,
}

pub fn scrolled_points(delta_points: f32, direction: &ScrollDirection) -> f32 {
    match direction.precise && !direction.inverted {
        true => -delta_points,
        false => delta_points,
    }
}

pub fn scrolled(
    point: RegionPoint,
    delta_x_points: f32,
    delta_y_points: f32,
    flags: usize,
    direction: &ScrollDirection,
) -> RegionEvent {
    let modifiers = modifiers_of(flags);
    let delta_x_points = scrolled_points(delta_x_points, direction);
    let delta_y_points = scrolled_points(delta_y_points, direction);

    if modifiers == KeyModifiers::default() {
        return RegionEvent::Scrolled { point, delta_x_points, delta_y_points };
    }

    RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_origin_moves_from_the_bottom_left_to_the_top_left() {
        let point = point_in_window(40.0, 760.0, 800.0);

        assert_eq!(point, RegionPoint { x: 40.0, y: 40.0 });
    }

    #[test]
    fn every_modifier_flag_is_read() {
        let every = modifiers_of(SHIFT_FLAG | CONTROL_FLAG | OPTION_FLAG | COMMAND_FLAG);

        assert_eq!(every, KeyModifiers { shift: true, control: true, option: true, command: true, numeric_pad: false });
        assert_eq!(modifiers_of(0), KeyModifiers::default());
    }

    #[test]
    fn a_plain_scroll_and_a_modified_scroll_are_different_events() {
        let point = RegionPoint { x: 10.0, y: 10.0 };

        let wheel = ScrollDirection { precise: false, inverted: false };

        assert!(matches!(scrolled(point, 0.0, 4.0, 0, &wheel), RegionEvent::Scrolled { .. }));
        assert!(matches!(scrolled(point, 0.0, 4.0, COMMAND_FLAG, &wheel), RegionEvent::ModifiedScroll { .. }));
    }

    #[test]
    fn the_second_button_is_the_secondary_one() {
        assert_eq!(button_of(1), LogicalPointerButton::Secondary);
        assert_eq!(button_of(2), LogicalPointerButton::Middle);
        assert_eq!(button_of(0), LogicalPointerButton::Primary);
    }

    #[test]
    fn the_fourth_and_fifth_buttons_are_back_and_forward_never_a_left_click() {
        assert_eq!(button_of(3), LogicalPointerButton::Back);
        assert_eq!(button_of(4), LogicalPointerButton::Forward);
    }
}

#[cfg(test)]
mod scroll_direction_tests {
    use super::*;

    #[test]
    fn a_trackpad_follows_the_fingers_the_way_the_three_d_view_does() {
        let natural = ScrollDirection { precise: true, inverted: true };
        let classic = ScrollDirection { precise: true, inverted: false };
        let wheel = ScrollDirection { precise: false, inverted: false };

        assert_eq!(scrolled_points(4.0, &natural), 4.0);
        assert_eq!(scrolled_points(4.0, &classic), -4.0);
        assert_eq!(scrolled_points(4.0, &wheel), 4.0);
    }
}
