use std::collections::HashMap;
use std::sync::Arc;

use crate::glyph_raster::fixed_arithmetic::{pixel_ceil, pixel_round};
use melyth_interface_draw::draw_list::{TextFace, TextStyle};

use crate::glyph_atlas::cached_glyph::{CachedGlyph, GlyphKey};
use crate::glyph_atlas::face_font::FaceFont;
use crate::glyph_atlas::glyph_key_hasher::GlyphKeyHashBuilder;
use crate::glyph_atlas::glyph_size::GlyphSize;
use crate::glyph_atlas::glyph_source::GlyphSource;
use crate::glyph_atlas::kerning_key::KerningKey;
use crate::glyph_atlas::line_metrics::LineMetrics;
use crate::glyph_atlas::printable_characters::drawn_character;
use crate::glyph_atlas::text_style_look::text_style_weight;

const ELLIPSIS: char = '\u{2026}';
const FIRST_PREPARED_CHARACTER: u8 = b' ';
const LAST_PREPARED_CHARACTER: u8 = b'~';

#[derive(Clone)]
pub struct TextMeasure {
    pub(crate) interface_face: Arc<FaceFont>,
    pub(crate) monospace_face: Option<Arc<FaceFont>>,
    pub(crate) emoji_face: Arc<FaceFont>,
    pub(crate) pixels_per_point: f32,
    pub(crate) worn_style: TextStyle,
    pub(crate) glyphs: HashMap<GlyphKey, CachedGlyph, GlyphKeyHashBuilder>,
    pub(crate) kerning: HashMap<KerningKey, i64, GlyphKeyHashBuilder>,
}

impl TextMeasure {
    pub fn detached(&self) -> TextMeasure {
        TextMeasure {
            interface_face: Arc::clone(&self.interface_face),
            monospace_face: self.monospace_face.clone(),
            emoji_face: Arc::clone(&self.emoji_face),
            pixels_per_point: self.pixels_per_point,
            worn_style: self.worn_style,
            glyphs: self.glyphs.iter().map(|(key, glyph)| (*key, glyph.unplaced())).collect(),
            kerning: self.kerning.clone(),
        }
    }

    pub fn learn_from(&mut self, learned: TextMeasure) {
        if learned.pixels_per_point != self.pixels_per_point {
            return;
        }

        for (key, glyph) in learned.glyphs {
            self.glyphs.entry(key).or_insert(glyph);
        }

        for (key, kerning) in learned.kerning {
            self.kerning.entry(key).or_insert(kerning);
        }
    }

    pub fn prepare_printable_metrics(&mut self, face: TextFace, size_points: f32) {
        let Some(size) = self.glyph_size(size_points) else { return };

        for code in FIRST_PREPARED_CHARACTER..=LAST_PREPARED_CHARACTER {
            self.ensure_glyph_metrics(face, char::from(code), size);
        }
    }

    pub fn prepared_glyph_count(&self) -> usize {
        self.glyphs.len()
    }

    pub fn worn_style(&self) -> TextStyle {
        self.worn_style
    }

    pub fn wear_style(&mut self, style: TextStyle) -> TextStyle {
        std::mem::replace(&mut self.worn_style, style)
    }

    pub fn pixels_per_point(&self) -> f32 {
        self.pixels_per_point
    }

    pub fn line_metrics(&self, size_points: f32) -> LineMetrics {
        self.line_metrics_in(TextFace::Interface, size_points)
    }

    pub fn line_metrics_in(&self, face: TextFace, size_points: f32) -> LineMetrics {
        self.face_font(face).unit_line_metrics.scaled_by(size_points)
    }

    pub fn measure_width_points(&mut self, text: &str, size_points: f32) -> f32 {
        self.measure_width_points_in(TextFace::Interface, text, size_points)
    }

    pub fn measure_width_points_in(&mut self, face: TextFace, text: &str, size_points: f32) -> f32 {
        let Some(size) = self.glyph_size(size_points) else { return 0.0 };

        let mut pen_right_26_6 = 0;
        let mut previous = None;
        let mut box_min_26_6 = i64::MAX;
        let mut box_max_26_6 = i64::MIN;

        for character in text.chars() {
            let Some(glyph) = self.stepped_glyph(face, character, size) else { continue };

            let pen_26_6 = self.pen_for(face, previous, &glyph, pen_right_26_6, size);

            pen_right_26_6 = pen_26_6 + glyph.metrics.advance_26_6;
            box_min_26_6 = box_min_26_6.min(pen_26_6.min(pen_26_6 + glyph.metrics.box_x_min_26_6));
            box_max_26_6 = box_max_26_6.max(if self.face_font(face).is_fixed_width() {
                pen_right_26_6
            } else {
                pen_right_26_6.max(pen_26_6 + glyph.metrics.box_x_max_26_6)
            });
            previous = Some(glyph);
        }

        if box_min_26_6 > box_max_26_6 {
            return 0.0;
        }

        let width_pixels = (pixel_ceil(box_max_26_6) >> 6) - (box_min_26_6 >> 6);

        width_pixels as f32 / self.pixels_per_point
    }

    pub fn fitted_text(&mut self, text: &str, size_points: f32, width_points: f32) -> String {
        self.fitted_text_in(TextFace::Interface, text, size_points, width_points)
    }

    pub fn fitted_text_in(&mut self, face: TextFace, text: &str, size_points: f32, width_points: f32) -> String {
        if self.measure_width_points_in(face, text, size_points) <= width_points {
            return text.to_owned();
        }
        let Some(size) = self.glyph_size(size_points) else { return String::new() };

        let ellipsis_pixels = self.ensure_glyph_metrics(face, ELLIPSIS, size).metrics.advance_26_6 as f32 / 64.0;
        let available_pixels = width_points * self.pixels_per_point - ellipsis_pixels;
        if available_pixels < 0.0 {
            return String::new();
        }

        let kept_byte_count = self.count_prefix_bytes_within(face, text, size, available_pixels);
        let kept_prefix = text[..kept_byte_count].trim_end();
        let mut fitted = String::with_capacity(kept_prefix.len() + ELLIPSIS.len_utf8());

        fitted.push_str(kept_prefix);
        fitted.push(ELLIPSIS);

        fitted
    }

    pub(crate) fn glyph_size(&self, size_points: f32) -> Option<GlyphSize> {
        self.styled_glyph_size(self.worn_style, size_points)
    }

    pub(crate) fn styled_glyph_size(&self, style: TextStyle, size_points: f32) -> Option<GlyphSize> {
        GlyphSize::from_pixels(size_points * self.pixels_per_point, text_style_weight(style))
    }

    pub(crate) fn face_font(&self, face: TextFace) -> &FaceFont {
        match (face, &self.monospace_face) {
            (TextFace::Monospace, Some(monospace_face)) => monospace_face,
            _ => &self.interface_face,
        }
    }

    pub(crate) fn source_font(&self, face: TextFace, source: GlyphSource) -> &FaceFont {
        match source {
            GlyphSource::TextFace => self.face_font(face),
            GlyphSource::EmojiFallback => &self.emoji_face,
        }
    }

    pub(crate) fn kerning_26_6(
        &mut self,
        face: TextFace,
        previous_glyph_index: u16,
        glyph_index: u16,
        size: GlyphSize,
    ) -> i64 {
        let key = KerningKey { face, left_glyph: previous_glyph_index, right_glyph: glyph_index, size };

        if let Some(kerning) = self.kerning.get(&key) {
            return *kerning;
        }

        let kerning = self.face_font(face).kerning_26_6(previous_glyph_index, glyph_index, size);

        self.kerning.insert(key, kerning);

        kerning
    }

    pub(crate) fn pen_for(
        &mut self,
        face: TextFace,
        previous: Option<CachedGlyph>,
        glyph: &CachedGlyph,
        pen_right_26_6: i64,
        size: GlyphSize,
    ) -> i64 {
        if self.face_font(face).is_fixed_width() {
            return pen_right_26_6;
        }

        let mut adjustment_26_6 = glyph.metrics.lsb_delta_26_6;

        if let Some(previous) = previous {
            adjustment_26_6 -= previous.metrics.rsb_delta_26_6;

            if previous.source == GlyphSource::TextFace && glyph.source == GlyphSource::TextFace {
                adjustment_26_6 += self.kerning_26_6(face, previous.glyph_index, glyph.glyph_index, size);
            }
        }

        pixel_round(pen_right_26_6 + adjustment_26_6)
    }

    pub(crate) fn stepped_glyph(&mut self, face: TextFace, character: char, size: GlyphSize) -> Option<CachedGlyph> {
        let drawn = drawn_character(character)?;

        Some(self.ensure_glyph_metrics(face, drawn, size))
    }

    pub(crate) fn ensure_glyph_metrics(&mut self, face: TextFace, character: char, size: GlyphSize) -> CachedGlyph {
        let key = GlyphKey { face, character, size };
        if let Some(cached) = self.glyphs.get(&key) {
            return *cached;
        }

        let font = self.face_font(face);
        let glyph_index = font.glyph_index(character);
        let fallback_index = self.emoji_face.glyph_index(character);
        let glyph = match glyph_index == 0 && fallback_index != 0 {
            true => CachedGlyph::measured_from(
                GlyphSource::EmojiFallback,
                fallback_index,
                self.emoji_face.glyph_metrics(fallback_index, size),
            ),
            false => CachedGlyph::measured(glyph_index, font.glyph_metrics(glyph_index, size)),
        };

        self.glyphs.insert(key, glyph);

        glyph
    }

    pub(crate) fn count_prefix_bytes_within(
        &mut self,
        face: TextFace,
        text: &str,
        size: GlyphSize,
        available_pixels: f32,
    ) -> usize {
        let available_26_6 = (available_pixels * 64.0).floor() as i64;
        let mut pen_right_26_6 = 0;
        let mut previous = None;

        for (byte_index, character) in text.char_indices() {
            let Some(glyph) = self.stepped_glyph(face, character, size) else { continue };

            let pen_26_6 = self.pen_for(face, previous, &glyph, pen_right_26_6, size);

            pen_right_26_6 = pen_26_6 + glyph.metrics.advance_26_6;
            if pen_right_26_6 > available_26_6 {
                return byte_index;
            }

            previous = Some(glyph);
        }

        text.len()
    }
}
