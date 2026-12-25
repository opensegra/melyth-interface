use crate::glyph_raster::glyph_outline::OutlineVector;

#[derive(Clone, Copy, Debug, Default)]
pub struct PhantomPoints {
    pub horizontal_origin: OutlineVector,
    pub horizontal_advance: OutlineVector,
    pub vertical_origin: OutlineVector,
    pub vertical_advance: OutlineVector,
}
