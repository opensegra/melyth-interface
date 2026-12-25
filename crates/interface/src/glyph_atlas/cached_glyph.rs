use melyth_interface_draw::draw_list::TextFace;

use crate::glyph_atlas::atlas_shelf_packer::AtlasSlot;
use crate::glyph_atlas::face_font::{GlyphBitmap, GlyphMetrics};
use crate::glyph_atlas::glyph_size::GlyphSize;
use crate::glyph_atlas::glyph_source::GlyphSource;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlyphKey {
    pub face: TextFace,
    pub character: char,
    pub size: GlyphSize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlyphPlacement {
    pub left_pixels: i64,
    pub top_pixels: i64,
    pub width_pixels: u32,
    pub height_pixels: u32,
    pub atlas_slot: Option<AtlasSlot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CachedGlyph {
    pub glyph_index: u16,
    pub source: GlyphSource,
    pub metrics: GlyphMetrics,
    pub placement: Option<GlyphPlacement>,
}

impl CachedGlyph {
    pub fn measured(glyph_index: u16, metrics: GlyphMetrics) -> Self {
        Self { glyph_index, source: GlyphSource::TextFace, metrics, placement: None }
    }

    pub fn measured_from(source: GlyphSource, glyph_index: u16, metrics: GlyphMetrics) -> Self {
        Self { glyph_index, source, metrics, placement: None }
    }

    pub fn unplaced(&self) -> Self {
        Self { placement: None, ..*self }
    }

    pub fn needs_rasterising(&self) -> bool {
        self.placement.is_none()
    }

    pub fn placed(&self, bitmap: &GlyphBitmap, atlas_slot: Option<AtlasSlot>) -> Self {
        Self {
            placement: Some(GlyphPlacement {
                left_pixels: bitmap.left_pixels,
                top_pixels: bitmap.top_pixels,
                width_pixels: bitmap.width_pixels,
                height_pixels: bitmap.height_pixels,
                atlas_slot,
            }),
            ..*self
        }
    }
}
