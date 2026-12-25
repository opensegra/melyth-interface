use melyth_interface_draw::draw_list::{FilledPolygon, MenuChevron};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::rgba::Rgba;

const LEAST_WIDTH_OVER_HEIGHT: f32 = 0.5;

pub fn menu_chevron(rect: PointRect, colour: Rgba) -> Option<MenuChevron> {
    if rect.height <= 0.0 || rect.width / rect.height < LEAST_WIDTH_OVER_HEIGHT {
        return None;
    }

    Some(MenuChevron { button: rect, colour })
}

pub fn menu_arrow_text_room_points(height: f32) -> f32 {
    (6.0 * height) / 10.0
}

const NUMBER_ARROW_VERTICES: [(f32, f32); 3] = [(-0.352_077, 0.532_607), (-0.352_077, -0.549_313), (0.33, -0.008_353)];
const NUMBER_ARROW_SIZE_FACTOR: f32 = 0.3;
const NUMBER_ARROW_CENTRE_FACTOR: f32 = 0.4;

pub fn number_arrow_polygon(zone: PointRect, points_left: bool, colour: Rgba) -> FilledPolygon {
    let size = NUMBER_ARROW_SIZE_FACTOR * zone.height;
    let inset = NUMBER_ARROW_CENTRE_FACTOR * zone.height;
    let centre_x = if points_left { zone.x + inset } else { zone.max_x() - inset };
    let centre_y = zone.y + 0.5 * zone.height;
    let towards = if points_left { -size } else { size };

    FilledPolygon {
        points: NUMBER_ARROW_VERTICES
            .iter()
            .map(|(offset_x, offset_y)| RegionPoint { x: centre_x + towards * offset_x, y: centre_y + size * offset_y })
            .collect(),
        colour,
    }
}

const HOLD_ACTION_VERTICES: [(f32, f32); 3] = [(0.0, 0.6), (0.6, 0.0), (-0.6, 0.0)];
const HOLD_ACTION_TURN: f32 = 0.707;
const HOLD_ACTION_SHIFT: (f32, f32) = (-1.7, 2.4);
const HOLD_ACTION_TRIA_SIZE: f32 = 0.75;
const HOLD_ACTION_SIZE_FACTOR: f32 = 0.4;
const HOLD_ACTION_CENTRE_X_FACTOR: f32 = 0.4;
const HOLD_ACTION_CENTRE_Y_FACTOR: f32 = 0.5;

pub fn hold_action_polygon(rect: PointRect, colour: Rgba) -> Option<FilledPolygon> {
    if rect.height <= 0.0 || rect.width <= 0.0 {
        return None;
    }

    let least = rect.height.min(rect.width);
    let size = -0.5 * HOLD_ACTION_TRIA_SIZE * least * HOLD_ACTION_SIZE_FACTOR;
    let centre_x = rect.max_x() - HOLD_ACTION_CENTRE_X_FACTOR * least;
    let centre_y = rect.max_y() - HOLD_ACTION_CENTRE_Y_FACTOR * least;
    let points = HOLD_ACTION_VERTICES
        .iter()
        .map(|(x, y)| {
            let turned = (HOLD_ACTION_TURN * (x - y), HOLD_ACTION_TURN * (x + y));
            let moved = (turned.0 + HOLD_ACTION_SHIFT.0, turned.1 + HOLD_ACTION_SHIFT.1);

            RegionPoint { x: centre_x + moved.0 * size, y: centre_y - moved.1 * size }
        })
        .collect();

    Some(FilledPolygon { points, colour })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_menu_button_carries_one_chevron_over_its_whole_rect() {
        let colour = Rgba::new(1.0, 1.0, 1.0, 1.0);
        let rect = PointRect::new(0.0, 0.0, 120.0, 20.0);

        assert_eq!(menu_chevron(rect, colour), Some(MenuChevron { button: rect, colour }));
    }

    #[test]
    fn a_number_field_s_arrows_point_outwards_from_four_tenths_of_its_height() {
        let colour = Rgba::new(1.0, 1.0, 1.0, 1.0);
        let zone = PointRect::new(100.0, 0.0, 14.0, 20.0);
        let left = number_arrow_polygon(zone, true, colour);
        let right = number_arrow_polygon(zone, false, colour);
        let tip_of = |polygon: &FilledPolygon| polygon.points[2].x;

        assert_eq!(left.points.len(), 3);
        assert_eq!(tip_of(&left), 100.0 + 0.4 * 20.0 - 0.3 * 20.0 * 0.33);
        assert_eq!(tip_of(&right), 114.0 - 0.4 * 20.0 + 0.3 * 20.0 * 0.33);
        assert!(tip_of(&left) < left.points[0].x);
        assert!(tip_of(&right) > right.points[0].x);
    }

    #[test]
    fn the_hold_action_mark_is_a_right_angle_in_the_lower_right_corner() {
        let colour = Rgba::new(1.0, 1.0, 1.0, 1.0);
        let side = 40.0;
        let rect = PointRect::new(0.0, 0.0, side, side);
        let Some(polygon) = hold_action_polygon(rect, colour) else {
            panic!("a square button carries the hold-action mark");
        };

        let rounded = |number: f32| (number * 1000.0).round() / 1000.0;
        let corners: Vec<(f32, f32)> =
            polygon.points.iter().map(|point| (rounded(point.x), rounded(point.y))).collect();
        let size = 0.5 * 0.75 * 0.4 * side;
        let turned = 0.707 * 0.6;
        let right = rounded(side - 0.4 * side + (1.7 + turned) * size);
        let bottom = rounded(side - 0.5 * side + (2.4 + turned) * size);
        let leg = rounded(2.0 * turned * size);

        assert_eq!(polygon.points.len(), 3);
        assert_eq!(corners[0], (right, bottom));
        assert_eq!(corners[1], (rounded(right - leg), bottom));
        assert_eq!(corners[2], (right, rounded(bottom - leg)));
    }

    #[test]
    fn a_zero_sized_button_carries_no_hold_action_mark() {
        let colour = Rgba::new(1.0, 1.0, 1.0, 1.0);

        assert!(hold_action_polygon(PointRect::new(0.0, 0.0, 40.0, 0.0), colour).is_none());
        assert!(hold_action_polygon(PointRect::new(0.0, 0.0, 0.0, 40.0), colour).is_none());
    }

    #[test]
    fn a_button_too_narrow_to_fit_the_chevron_draws_none() {
        let colour = Rgba::new(1.0, 1.0, 1.0, 1.0);

        assert!(menu_chevron(PointRect::new(0.0, 0.0, 9.0, 20.0), colour).is_none());
        assert!(menu_chevron(PointRect::new(0.0, 0.0, 20.0, 0.0), colour).is_none());
    }
}
