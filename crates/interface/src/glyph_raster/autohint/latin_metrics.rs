use super::latin_blue_zones::{
    LATIN_BLUE_ACTIVE, LATIN_BLUE_ADJUSTMENT, LATIN_BLUE_SUB_TOP, LatinBlue, compute_latin_blue_zones,
};
use super::stem_widths::compute_standard_widths;
use super::style_classes::StyleClass;
use crate::glyph_raster::fixed_arithmetic::{multiply_divide, multiply_fixed, pixel_round};
use crate::glyph_raster::unscaled_glyph_source::UnscaledGlyphSource;

#[derive(Clone, Debug)]
pub struct LatinMetrics {
    pub units_per_em: i64,
    pub horizontal_scale: i64,
    pub vertical_scale: i64,
    pub vertical_widths_font_units: Vec<i64>,
    pub vertical_edge_distance_threshold: i64,
    pub blues: Vec<LatinBlue>,
    vertical_requested_scale: i64,
}

impl LatinMetrics {
    pub fn initialize<S: UnscaledGlyphSource>(source: &S, style_class: &StyleClass) -> Option<Self> {
        let units_per_em = i64::from(source.face_metrics().units_per_em);
        let [_, vertical] = compute_standard_widths(source, style_class.script, units_per_em);
        let blues = compute_latin_blue_zones(source, style_class.blue_stringset, units_per_em);
        if blues.is_empty() {
            return None;
        }

        Some(Self {
            units_per_em,
            horizontal_scale: 0,
            vertical_scale: 0,
            vertical_widths_font_units: vertical.widths_font_units,
            vertical_edge_distance_threshold: vertical.edge_distance_threshold,
            blues,
            vertical_requested_scale: 0,
        })
    }

    pub fn scale(&mut self, x_scale: i64, y_scale: i64) {
        self.horizontal_scale = x_scale;
        if self.vertical_requested_scale == y_scale {
            return;
        }

        self.vertical_requested_scale = y_scale;
        self.vertical_scale = self.x_height_aligned_scale(y_scale);

        let scale = self.vertical_scale;

        for blue in &mut self.blues {
            blue.reference.scaled = multiply_fixed(blue.reference.font_units, scale);
            blue.reference.fitted = blue.reference.scaled;
            blue.overshoot.scaled = multiply_fixed(blue.overshoot.font_units, scale);
            blue.overshoot.fitted = blue.overshoot.scaled;
            blue.flags &= !LATIN_BLUE_ACTIVE;

            let dist = multiply_fixed(blue.reference.font_units - blue.overshoot.font_units, scale);

            if (-48..=48).contains(&dist) {
                let magnitude = match dist.abs() {
                    0..32 => 0,
                    32..48 => 32,
                    _ => 64,
                };
                let zone_delta = if dist < 0 { -magnitude } else { magnitude };

                blue.reference.fitted = pixel_round(blue.reference.scaled);
                blue.overshoot.fitted = blue.reference.fitted - zone_delta;
                blue.flags |= LATIN_BLUE_ACTIVE;
            }
        }

        self.deactivate_overlapping_sub_top_zones();
    }

    fn x_height_aligned_scale(&self, scale: i64) -> i64 {
        let Some(blue) = self.blues.iter().find(|blue| blue.flags & LATIN_BLUE_ADJUSTMENT != 0) else { return scale };

        let scaled = multiply_fixed(blue.overshoot.font_units, scale);
        let fitted = (scaled + 40) & !63;
        if scaled == fitted {
            return scale;
        }

        let new_scale = multiply_divide(scale, fitted, scaled);
        let mut max_height = self.units_per_em;

        for blue in &self.blues {
            max_height = max_height.max(blue.ascender);
            max_height = max_height.max(-blue.descender);
        }

        let dist = multiply_fixed(max_height, new_scale - scale);

        if (-127..128).contains(&dist) { new_scale } else { scale }
    }

    fn deactivate_overlapping_sub_top_zones(&mut self) {
        for index in 0..self.blues.len() {
            let blue = self.blues[index];
            if blue.flags & LATIN_BLUE_SUB_TOP == 0 || blue.flags & LATIN_BLUE_ACTIVE == 0 {
                continue;
            }

            let overlaps = self.blues.iter().any(|other| {
                other.flags & LATIN_BLUE_SUB_TOP == 0
                    && other.flags & LATIN_BLUE_ACTIVE != 0
                    && other.reference.fitted <= blue.overshoot.fitted
                    && other.overshoot.fitted >= blue.reference.fitted
            });

            if overlaps {
                self.blues[index].flags &= !LATIN_BLUE_ACTIVE;
            }
        }
    }
}
