use melyth_interface_draw::draw_list::FilledPolygon;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::rgba::Rgba;

use crate::popup::popup_geometry::popover_arrow_points;

const OUTLINE_STEP_POINTS: f32 = 1.0;

pub fn popover_arrow_polygons(
    panel: PointRect,
    anchor_centre_x_points: f32,
    points_up: bool,
    inner: Rgba,
    outline: Rgba,
) -> Vec<FilledPolygon> {
    let half_points = popover_arrow_points();
    let clear_points = 2.0 * half_points;

    if panel.width < 2.0 * clear_points {
        return Vec::new();
    }

    let centre_x = anchor_centre_x_points.clamp(panel.x + clear_points, panel.max_x() - clear_points);
    let towards = if points_up { -1.0 } else { 1.0 };
    let edge_y = if points_up { panel.y } else { panel.max_y() };
    let triangle_at = |base_y: f32, colour: Rgba| FilledPolygon {
        points: vec![
            RegionPoint { x: centre_x - half_points, y: base_y },
            RegionPoint { x: centre_x + half_points, y: base_y },
            RegionPoint { x: centre_x, y: base_y + towards * half_points },
        ],
        colour,
    };

    vec![triangle_at(edge_y, outline), triangle_at(edge_y - towards * OUTLINE_STEP_POINTS, inner)]
}
