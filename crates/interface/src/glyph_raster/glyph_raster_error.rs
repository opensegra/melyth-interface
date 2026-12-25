#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum GlyphRasterError {
    #[error("the font could not be read: {reason}. Use a TrueType or OpenType font with glyf outlines")]
    FontRejected { reason: &'static str },
    #[error("the font's {table} table is malformed: {reason}")]
    MalformedTable { table: &'static str, reason: &'static str },
    #[error("glyph {glyph_index} is not in the font, which has {glyph_count} glyphs")]
    GlyphOutOfRange { glyph_index: u32, glyph_count: u32 },
    #[error("glyph {glyph_index} could not be loaded: {reason}")]
    GlyphMalformed { glyph_index: u32, reason: &'static str },
    #[error("the outline could not be rendered: {reason}")]
    RenderFailed { reason: &'static str },
}
