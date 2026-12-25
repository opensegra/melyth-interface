use crate::render_interface_painter::pixel_clip::PixelClip;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuarterTurns(u8);

impl QuarterTurns {
    pub fn from_count(count: u8) -> Self {
        Self(count % 4)
    }

    pub fn is_upright(self) -> bool {
        self.0 == 0
    }

    pub fn shader_code(self) -> f32 {
        f32::from(self.0)
    }

    pub fn turned_point(self, (x, y): (f32, f32), (pivot_x, pivot_y): (f32, f32)) -> (f32, f32) {
        let (along, across) = (x - pivot_x, y - pivot_y);
        let (turned_along, turned_across) = match self.0 {
            1 => (-across, along),
            2 => (-along, -across),
            3 => (across, -along),
            _ => (along, across),
        };

        (pivot_x + turned_along, pivot_y + turned_across)
    }

    pub fn turned_rect(self, rect: PixelClip, pivot: (f32, f32)) -> PixelClip {
        let (first_x, first_y) = self.turned_point((rect.min_x, rect.min_y), pivot);
        let (second_x, second_y) = self.turned_point((rect.max_x, rect.max_y), pivot);

        PixelClip {
            min_x: first_x.min(second_x),
            min_y: first_y.min(second_y),
            max_x: first_x.max(second_x),
            max_y: first_y.max(second_y),
        }
    }
}
