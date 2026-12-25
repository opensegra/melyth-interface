use crate::layout::header_side::HeaderSide;
use melyth_interface_draw::point_rect::PointRect;
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

pub const HEADER_HEIGHT_POINTS: f32 = HEADER_POINTS;
pub const TOOL_SETTINGS_HEIGHT_POINTS: f32 = 26.0;
pub const SIDEBAR_WIDTH_POINTS: f32 = 240.0;
pub const SMALLEST_CANVAS_WIDTH_POINTS: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageEditorGeometry {
    pub header: PointRect,
    pub tool_settings: Option<PointRect>,
    pub canvas: PointRect,
    pub sidebar: Option<PointRect>,
}

impl ImageEditorGeometry {
    pub fn of_region(
        width_points: f32,
        height_points: f32,
        shows_sidebar: bool,
        shows_tool_settings: bool,
        side: HeaderSide,
    ) -> Self {
        let width = width_points.max(0.0);
        let whole = PointRect::new(0.0, 0.0, width, height_points.max(0.0));
        let (header, below_header) = side.split(whole, HEADER_HEIGHT_POINTS);
        let strip_height = if shows_tool_settings { TOOL_SETTINGS_HEIGHT_POINTS.min(below_header.height) } else { 0.0 };
        let top = below_header.y + strip_height;
        let body_height = (below_header.height - strip_height).max(0.0);
        let sidebar_width =
            if shows_sidebar { SIDEBAR_WIDTH_POINTS.min((width - SMALLEST_CANVAS_WIDTH_POINTS).max(0.0)) } else { 0.0 };
        let sidebar =
            (sidebar_width > 0.0).then(|| PointRect::new(width - sidebar_width, top, sidebar_width, body_height));
        let tool_settings = (strip_height > 0.0).then(|| PointRect::new(0.0, below_header.y, width, strip_height));

        Self { header, tool_settings, canvas: PointRect::new(0.0, top, width - sidebar_width, body_height), sidebar }
    }
}
