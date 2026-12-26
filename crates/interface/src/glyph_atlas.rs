mod atlas_shelf_packer;
mod cached_glyph;
mod face_font;
pub mod glyph_atlas_error;
mod glyph_key_hasher;
pub mod glyph_quad;
mod glyph_size;
mod glyph_source;
pub mod interface_font;
mod kerning_key;
pub mod line_metrics;
mod printable_characters;
mod stand_in_glyph;
pub mod text_measure;
pub mod text_style_look;

use std::collections::HashMap;

use melyth_interface_draw::draw_list::{TextFace, TextRun, TextStyle};
use melyth_interface_draw::point_rect::PointRect;

use crate::glyph_atlas::atlas_shelf_packer::AtlasShelfPacker;
use crate::glyph_atlas::cached_glyph::GlyphKey;
use crate::glyph_atlas::face_font::FaceFont;
use crate::glyph_atlas::glyph_atlas_error::GlyphAtlasError;
use crate::glyph_atlas::glyph_quad::GlyphQuad;
use crate::glyph_atlas::glyph_size::GlyphSize;
use crate::glyph_atlas::interface_font::EMOJI_FONT_BYTES;
use crate::glyph_atlas::printable_characters::drawn_character;
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::glyph_atlas::text_style_look::widget_text_points;

const RASTERISE_ATTEMPTS: usize = 2;
const POSITION_NUDGE: f32 = 0.1;
const POSITION_NUDGE_LOW: f32 = 0.4;
const POSITION_NUDGE_HIGH: f32 = 0.6;

pub struct GlyphAtlas {
    measure: TextMeasure,
    packer: AtlasShelfPacker,
    revision: u64,
    atlas_clear_count: u64,
}

impl std::ops::Deref for GlyphAtlas {
    type Target = TextMeasure;

    fn deref(&self) -> &TextMeasure {
        &self.measure
    }
}

impl std::ops::DerefMut for GlyphAtlas {
    fn deref_mut(&mut self) -> &mut TextMeasure {
        &mut self.measure
    }
}

impl GlyphAtlas {
    pub fn text_measure(&self) -> TextMeasure {
        self.measure.detached()
    }

    pub fn new(font_bytes: &[u8], pixels_per_point: f32) -> Result<Self, GlyphAtlasError> {
        if !pixels_per_point.is_finite() || pixels_per_point <= 0.0 {
            return Err(GlyphAtlasError::InvalidPixelsPerPoint { pixels_per_point });
        }

        let interface_face = FaceFont::shared(font_bytes)?;
        let emoji_face = FaceFont::shared(EMOJI_FONT_BYTES)?;

        let mut atlas = Self {
            measure: TextMeasure {
                interface_face,
                monospace_face: None,
                emoji_face,
                pixels_per_point,
                worn_style: TextStyle::Widget,
                glyphs: HashMap::default(),
                kerning: HashMap::default(),
            },
            packer: AtlasShelfPacker::new(),
            revision: 0,
            atlas_clear_count: 0,
        };

        atlas.measure.prepare_printable_metrics(TextFace::Interface, widget_text_points());

        Ok(atlas)
    }

    pub fn set_monospace_font(&mut self, font_bytes: &[u8]) -> Result<(), GlyphAtlasError> {
        let monospace_face = FaceFont::shared(font_bytes)?;

        self.measure.monospace_face = Some(monospace_face);
        self.measure.glyphs.retain(|key, _| key.face != TextFace::Monospace);
        self.measure.kerning.retain(|key, _| key.face != TextFace::Monospace);

        Ok(())
    }

    pub fn set_pixels_per_point(&mut self, pixels_per_point: f32) {
        if !pixels_per_point.is_finite() || pixels_per_point <= 0.0 || pixels_per_point == self.pixels_per_point {
            return;
        }

        self.measure.pixels_per_point = pixels_per_point;
        self.measure.glyphs.clear();
        self.measure.kerning.clear();
        self.clear_atlas();
        self.measure.prepare_printable_metrics(TextFace::Interface, widget_text_points());
    }

    pub fn glyph_quads(&mut self, run: &TextRun) -> Vec<GlyphQuad> {
        self.glyph_quads_in(TextFace::Interface, run)
    }

    pub fn glyph_quads_in(&mut self, face: TextFace, run: &TextRun) -> Vec<GlyphQuad> {
        let Some(size) = self.styled_glyph_size(run.style, run.size_points) else { return Vec::new() };

        self.ensure_text_rasterised(face, &run.text, size);

        self.place_glyph_quads(face, run, size)
    }

    pub fn atlas_pixels(&self) -> (&[u8], u32, u32) {
        let side_pixels = self.packer.side_pixels();

        (self.packer.coverage(), side_pixels, side_pixels)
    }

    pub fn is_renderer_prepared(&self) -> bool {
        self.measure.interface_face.is_thread_renderer_prepared()
    }

    pub fn atlas_revision(&self) -> u64 {
        self.revision
    }

    fn ensure_text_rasterised(&mut self, face: TextFace, text: &str, size: GlyphSize) {
        for _attempt in 0..RASTERISE_ATTEMPTS {
            let clear_count_before = self.atlas_clear_count;

            for character in text.chars() {
                self.ensure_glyph_rasterised(face, character, size);
            }

            if self.atlas_clear_count == clear_count_before {
                return;
            }
        }
    }

    fn ensure_glyph_rasterised(&mut self, face: TextFace, character: char, size: GlyphSize) {
        let Some(drawn) = drawn_character(character) else { return };

        let cached = self.ensure_glyph_metrics(face, drawn, size);
        let key = GlyphKey { face, character: drawn, size };
        if !cached.needs_rasterising() {
            return;
        }

        let (_, bitmap) = self.source_font(face, cached.source).rasterised_glyph(cached.glyph_index, size);
        let has_coverage = bitmap.width_pixels > 0 && bitmap.height_pixels > 0;
        let slot = if has_coverage && AtlasShelfPacker::can_ever_hold(bitmap.width_pixels, bitmap.height_pixels) {
            match self.packer.reserve_slot(bitmap.width_pixels, bitmap.height_pixels) {
                Some(slot) => Some(slot),
                None => {
                    self.clear_atlas();
                    self.packer.reserve_slot(bitmap.width_pixels, bitmap.height_pixels)
                }
            }
        } else {
            None
        };

        if let Some(slot) = slot {
            self.packer.write_coverage(slot, bitmap.width_pixels, &bitmap.coverage);
            self.revision += 1;
        }

        if let Some(stored) = self.measure.glyphs.get_mut(&key) {
            *stored = cached.placed(&bitmap, slot);
        }
    }

    fn clear_atlas(&mut self) {
        self.packer.clear();
        for cached in self.measure.glyphs.values_mut() {
            cached.placement = None;
        }

        self.atlas_clear_count += 1;
        self.revision += 1;
    }

    fn place_glyph_quads(&mut self, face: TextFace, run: &TextRun, size: GlyphSize) -> Vec<GlyphQuad> {
        let pixels_per_point = self.measure.pixels_per_point;
        let atlas_side = self.packer.side_pixels() as f32;
        let origin_x_pixels = position_pixels_rounded_up(run.baseline_origin.x * pixels_per_point);
        let baseline_y_pixels = -position_pixels_rounded_up(-run.baseline_origin.y * pixels_per_point);
        let mut pen_right_26_6 = 0;
        let mut previous = None;
        let mut quads = Vec::with_capacity(run.text.len());

        for character in run.text.chars() {
            let Some(cached) = self.stepped_glyph(face, character, size) else { continue };

            let pen_26_6 = self.pen_for(face, previous, &cached, pen_right_26_6, size);

            pen_right_26_6 = pen_26_6 + cached.metrics.advance_26_6;
            previous = Some(cached);

            let Some(placement) = cached.placement else { continue };
            let Some(slot) = placement.atlas_slot else { continue };

            let width_pixels = placement.width_pixels as f32;
            let height_pixels = placement.height_pixels as f32;
            let left_pixels = (origin_x_pixels + (pen_26_6 >> 6) + placement.left_pixels) as f32;
            let top_pixels = (baseline_y_pixels - placement.top_pixels) as f32;
            let rect = PointRect::new(
                left_pixels / pixels_per_point,
                top_pixels / pixels_per_point,
                width_pixels / pixels_per_point,
                height_pixels / pixels_per_point,
            );
            let u_start = slot.x_pixels as f32 / atlas_side;
            let v_start = slot.y_pixels as f32 / atlas_side;
            let atlas_uv =
                [u_start, v_start, u_start + width_pixels / atlas_side, v_start + height_pixels / atlas_side];

            if run.clip.is_none_or(|clip| rects_overlap(&rect, &clip)) {
                quads.push(GlyphQuad { rect, atlas_uv });
            }
        }

        quads
    }
}

fn position_pixels_rounded_up(position_pixels: f32) -> i64 {
    let remainder = position_pixels - position_pixels.floor();
    let nudged = if remainder > POSITION_NUDGE_LOW && remainder < POSITION_NUDGE_HIGH {
        if remainder < 0.5 { position_pixels - POSITION_NUDGE } else { position_pixels + POSITION_NUDGE }
    } else {
        position_pixels
    };

    (nudged + 0.5).floor() as i64
}

fn rects_overlap(first: &PointRect, second: &PointRect) -> bool {
    first.x < second.max_x() && second.x < first.max_x() && first.y < second.max_y() && second.y < first.max_y()
}
