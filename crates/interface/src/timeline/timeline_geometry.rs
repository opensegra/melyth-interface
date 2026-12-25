use crate::layout::header_side::HeaderSide;
use melyth_interface_draw::point_rect::PointRect;
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

pub const UNIT_POINTS: f32 = 20.0;
pub const HEADER_HEIGHT_POINTS: f32 = HEADER_POINTS;
pub const SCRUB_HEIGHT_POINTS: f32 = 23.0;
pub const KEY_ROW_GAP_POINTS: f32 = 2.0;
pub const KEY_ROW_HEIGHT_POINTS: f32 = 16.0;
pub const KEY_SIDE_POINTS: f32 = 0.5 * UNIT_POINTS;
pub const SMALLEST_GRID_GAP_POINTS: f32 = 45.0;
pub const RULER_BASELINE_BELOW_CENTRE_POINTS: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimelineGeometry {
    pub header: PointRect,
    pub frame_area: PointRect,
    pub scrub_strip: PointRect,
    pub key_row_centre_y: f32,
}

impl TimelineGeometry {
    pub fn of_region(width_points: f32, height_points: f32, side: HeaderSide) -> Self {
        let whole = PointRect::new(0.0, 0.0, width_points.max(0.0), height_points.max(0.0));
        let (header, frame_area) = side.split(whole, HEADER_HEIGHT_POINTS);
        let scrub_strip =
            PointRect::new(0.0, frame_area.y, frame_area.width, SCRUB_HEIGHT_POINTS.min(frame_area.height));

        Self {
            header,
            frame_area,
            scrub_strip,
            key_row_centre_y: scrub_strip.max_y() + KEY_ROW_GAP_POINTS + 0.5 * KEY_ROW_HEIGHT_POINTS,
        }
    }

    pub fn keys_area(&self) -> PointRect {
        let top = self.scrub_strip.max_y();

        PointRect::new(self.frame_area.x, top, self.frame_area.width, (self.frame_area.max_y() - top).max(0.0))
    }
}
