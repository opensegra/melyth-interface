use crate::glyph_raster::glyph_outline::RasterGlyphOutline;
use crate::glyph_raster::glyph_raster_error::GlyphRasterError;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FaceMetricsUnits {
    pub units_per_em: u16,
    pub ascender: i16,
    pub descender: i16,
    pub height: i16,
    pub max_advance_width: i16,
    pub is_fixed_width: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SizeMetrics {
    pub x_ppem: u16,
    pub y_ppem: u16,
    pub x_scale: i64,
    pub y_scale: i64,
    pub ascender: i64,
    pub descender: i64,
    pub height: i64,
    pub max_advance: i64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnscaledGlyphMetrics {
    pub horizontal_advance: i64,
    pub vertical_advance: i64,
    pub horizontal_bearing_x: i64,
    pub horizontal_bearing_y: i64,
    pub vertical_bearing_x: i64,
    pub vertical_bearing_y: i64,
    pub linear_horizontal_advance: i64,
    pub linear_vertical_advance: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnscaledGlyph {
    pub outline: RasterGlyphOutline,
    pub metrics: UnscaledGlyphMetrics,
}

pub trait UnscaledGlyphSource {
    fn face_metrics(&self) -> FaceMetricsUnits;

    fn size_metrics(&self) -> SizeMetrics;

    fn glyph_count(&self) -> u32;

    fn glyph_index(&self, character_code: u32) -> u32;

    fn mapped_characters(&self) -> Vec<(u32, u32)>;

    fn unscaled_glyph(&self, glyph_index: u32) -> Result<UnscaledGlyph, GlyphRasterError>;
}
