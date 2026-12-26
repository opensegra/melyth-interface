use crate::glyph_raster::interface_glyph_renderer::RenderedSize;

const SIZE_STEPS_PER_PIXEL: f32 = 64.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlyphSize {
    pub sixty_fourths_of_pixel: u32,
    pub weight: u16,
}

impl GlyphSize {
    pub fn rendered(self) -> RenderedSize {
        RenderedSize { size_26_6: i64::from(self.sixty_fourths_of_pixel), weight: self.weight }
    }

    pub fn from_pixels(size_pixels: f32, weight: u16) -> Option<Self> {
        let sixty_fourths = (size_pixels * SIZE_STEPS_PER_PIXEL).round();
        if !sixty_fourths.is_finite() || sixty_fourths < 1.0 || sixty_fourths > u32::MAX as f32 {
            return None;
        }

        Some(Self { sixty_fourths_of_pixel: sixty_fourths as u32, weight })
    }
}
