use crate::layout::header_side::HeaderSide;
use melyth_interface_draw::point_rect::PointRect;
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

pub const HEADER_HEIGHT_POINTS: f32 = HEADER_POINTS;
pub const SIDEBAR_WIDTH_POINTS: f32 = 240.0;
pub const SIDEBAR_SMALLEST_CANVAS_POINTS: f32 = 120.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeEditorGeometry {
    pub header: PointRect,
    pub canvas: PointRect,
    pub sidebar: Option<PointRect>,
}

impl NodeEditorGeometry {
    pub fn of_region(width_points: f32, height_points: f32, shows_sidebar: bool, side: HeaderSide) -> Self {
        let width = width_points.max(0.0);
        let whole = PointRect::new(0.0, 0.0, width, height_points.max(0.0));
        let (header, body) = side.split(whole, HEADER_HEIGHT_POINTS);
        let sidebar_width = if shows_sidebar {
            SIDEBAR_WIDTH_POINTS.min((width - SIDEBAR_SMALLEST_CANVAS_POINTS).max(0.0))
        } else {
            0.0
        };
        let canvas_width = (width - sidebar_width).max(0.0);
        let sidebar = (sidebar_width > 0.0).then(|| PointRect::new(canvas_width, body.y, sidebar_width, body.height));

        Self { header, canvas: PointRect::new(0.0, body.y, canvas_width, body.height), sidebar }
    }
}
