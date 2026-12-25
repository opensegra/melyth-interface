use crate::glyph_raster::glyph_raster_error::GlyphRasterError;

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum GlyphAtlasError {
    #[error("the font could not be read: {reason}")]
    FontRejected { reason: &'static str },
    #[error("the font has no horizontal line metrics")]
    MissingHorizontalMetrics,
    #[error("pixels per point must be a finite number above zero, not {pixels_per_point}")]
    InvalidPixelsPerPoint { pixels_per_point: f32 },
    #[error(transparent)]
    Raster(#[from] GlyphRasterError),
}
