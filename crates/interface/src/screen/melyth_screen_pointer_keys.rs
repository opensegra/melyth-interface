use crate::hit_path::region_event::LogicalPointerButton;
use melyth_interface_draw::point_rect::RegionPoint;

pub const PRESS_VALUE: &str = "PRESS";

pub const CLICK_VALUE: &str = "CLICK";

pub const CLICK_DRAG_VALUE: &str = "CLICK_DRAG";

pub const DOUBLE_CLICK_VALUE: &str = "DOUBLE_CLICK";

pub const LEFT_MOUSE: &str = "LEFTMOUSE";

pub const RIGHT_MOUSE: &str = "RIGHTMOUSE";

pub const MIDDLE_MOUSE: &str = "MIDDLEMOUSE";

pub const BACK_MOUSE: &str = "BUTTON4MOUSE";

pub const FORWARD_MOUSE: &str = "BUTTON5MOUSE";

pub const DRAG_DIRECTIONS: [&str; 8] =
    ["east", "north_east", "north", "north_west", "west", "south_west", "south", "south_east"];

pub fn event_type_of(button: LogicalPointerButton) -> &'static str {
    match button {
        LogicalPointerButton::Primary => LEFT_MOUSE,
        LogicalPointerButton::Secondary => RIGHT_MOUSE,
        LogicalPointerButton::Middle => MIDDLE_MOUSE,
        LogicalPointerButton::Back => BACK_MOUSE,
        LogicalPointerButton::Forward => FORWARD_MOUSE,
    }
}

pub fn drag_direction_of(from: RegionPoint, to: RegionPoint) -> &'static str {
    let (right, up) = (to.x - from.x, from.y - to.y);
    let eighths = (4.0 * up.atan2(right) / std::f32::consts::PI).round() as i32;

    DRAG_DIRECTIONS[eighths.rem_euclid(8) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    const FROM: RegionPoint = RegionPoint { x: 100.0, y: 100.0 };

    fn towards(x: f32, y: f32) -> &'static str {
        drag_direction_of(FROM, RegionPoint { x: FROM.x + x, y: FROM.y + y })
    }

    #[test]
    fn a_drag_is_named_by_the_reference_s_eight_directions_with_up_the_screen_north() {
        assert_eq!(towards(20.0, 0.0), "east");
        assert_eq!(towards(0.0, -20.0), "north");
        assert_eq!(towards(-20.0, 0.0), "west");
        assert_eq!(towards(0.0, 20.0), "south");
        assert_eq!(towards(20.0, -20.0), "north_east");
        assert_eq!(towards(-20.0, 20.0), "south_west");
        assert_eq!(towards(15.0, 10.0), "south_east");
    }

    #[test]
    fn the_back_and_forward_buttons_are_the_reference_s_fourth_and_fifth() {
        assert_eq!(event_type_of(LogicalPointerButton::Back), "BUTTON4MOUSE");
        assert_eq!(event_type_of(LogicalPointerButton::Forward), "BUTTON5MOUSE");
    }
}
