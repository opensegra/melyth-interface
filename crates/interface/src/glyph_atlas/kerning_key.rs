use melyth_interface_draw::draw_list::TextFace;

use crate::glyph_atlas::glyph_size::GlyphSize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KerningKey {
    pub face: TextFace,
    pub left_glyph: u16,
    pub right_glyph: u16,
    pub size: GlyphSize,
}
