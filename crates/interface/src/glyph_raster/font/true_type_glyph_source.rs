use crate::glyph_raster::glyph_raster_error::GlyphRasterError;
use crate::glyph_raster::unscaled_glyph_source::{FaceMetricsUnits, SizeMetrics, UnscaledGlyph, UnscaledGlyphSource};

use super::glyph_loader::TrueTypeGlyphLoader;
use super::true_type_face::TrueTypeFace;

impl UnscaledGlyphSource for TrueTypeFace {
    fn face_metrics(&self) -> FaceMetricsUnits {
        self.face_metrics
    }

    fn size_metrics(&self) -> SizeMetrics {
        self.size_metrics
    }

    fn glyph_count(&self) -> u32 {
        self.glyph_count
    }

    fn glyph_index(&self, character_code: u32) -> u32 {
        self.character_map
            .as_ref()
            .map_or(0, |character_map| character_map.glyph_index(&self.font_bytes, character_code, self.glyph_count))
    }

    fn mapped_characters(&self) -> Vec<(u32, u32)> {
        if self.glyph_count == 0 {
            return Vec::new();
        }

        self.character_map
            .as_ref()
            .map_or_else(Vec::new, |character_map| character_map.mapped_characters(&self.font_bytes, self.glyph_count))
    }

    fn unscaled_glyph(&self, glyph_index: u32) -> Result<UnscaledGlyph, GlyphRasterError> {
        TrueTypeGlyphLoader::load_unscaled(self, glyph_index)
    }
}
