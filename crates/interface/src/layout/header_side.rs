use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::region_frame::{PlacedRegion, RegionAlignment, RegionType};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HeaderSide {
    #[default]
    Top,
    Bottom,
}

impl HeaderSide {
    pub fn of_placed(placed: &[PlacedRegion]) -> Self {
        let bottom = placed
            .iter()
            .find(|shown| shown.region == RegionType::Header)
            .is_some_and(|header| header.alignment == RegionAlignment::Bottom);

        if bottom { Self::Bottom } else { Self::Top }
    }

    pub fn split(self, whole: PointRect, header_height_points: f32) -> (PointRect, PointRect) {
        let height = header_height_points.clamp(0.0, whole.height.max(0.0));
        let body_height = (whole.height - height).max(0.0);

        match self {
            Self::Top => (
                PointRect::new(whole.x, whole.y, whole.width, height),
                PointRect::new(whole.x, whole.y + height, whole.width, body_height),
            ),
            Self::Bottom => (
                PointRect::new(whole.x, whole.y + body_height, whole.width, height),
                PointRect::new(whole.x, whole.y, whole.width, body_height),
            ),
        }
    }
}

pub fn in_strip_rows(strip: PointRect, point: RegionPoint) -> bool {
    point.y >= strip.y && point.y < strip.max_y()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bottom_header_takes_the_last_strip_and_leaves_the_body_above_it() {
        let whole = PointRect::new(10.0, 20.0, 300.0, 200.0);

        assert_eq!(
            HeaderSide::Top.split(whole, 26.0),
            (PointRect::new(10.0, 20.0, 300.0, 26.0), PointRect::new(10.0, 46.0, 300.0, 174.0))
        );
        assert_eq!(
            HeaderSide::Bottom.split(whole, 26.0),
            (PointRect::new(10.0, 194.0, 300.0, 26.0), PointRect::new(10.0, 20.0, 300.0, 174.0))
        );
        assert_eq!(HeaderSide::Bottom.split(whole, 400.0).0.height, 200.0, "a header never outgrows its area");
    }
}
