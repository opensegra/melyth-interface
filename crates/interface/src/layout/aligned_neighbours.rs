use melyth_interface_draw::draw_list::RoundedCorners;
use melyth_interface_draw::point_rect::PointRect;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlignedNeighbours {
    pub left: bool,
    pub right: bool,
    pub above: bool,
    pub below: bool,
}

impl AlignedNeighbours {
    pub const NONE: Self = Self { left: false, right: false, above: false, below: false };

    pub fn in_row(self, index: usize, count: usize) -> Self {
        Self { left: self.left || index > 0, right: self.right || index + 1 < count, ..self }
    }

    pub fn in_column(self, index: usize, count: usize) -> Self {
        Self { above: self.above || index > 0, below: self.below || index + 1 < count, ..self }
    }

    pub fn rounded_corners(self) -> RoundedCorners {
        let mut corner_bits = 0;

        if !self.above && !self.left {
            corner_bits |= RoundedCorners::TOP_LEFT.0;
        }
        if !self.above && !self.right {
            corner_bits |= RoundedCorners::TOP_RIGHT.0;
        }
        if !self.below && !self.right {
            corner_bits |= RoundedCorners::BOTTOM_RIGHT.0;
        }
        if !self.below && !self.left {
            corner_bits |= RoundedCorners::BOTTOM_LEFT.0;
        }

        RoundedCorners(corner_bits)
    }

    pub fn stitched_rect(self, rect: PointRect, pixel: f32) -> PointRect {
        let mut stitched = rect;

        if self.left {
            stitched.x -= pixel;
            stitched.width += pixel;
        }
        if self.above {
            stitched.y -= pixel;
            stitched.height += pixel;
        }

        stitched
    }
}
