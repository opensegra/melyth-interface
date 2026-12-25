use super::blue_stringsets::{BLUE_CJK_TOP, BlueString};
use super::outline_geometry::is_outline_well_formed;
use super::stem_widths::{BlueWidth, compute_standard_widths, sort_positions};
use super::style_classes::StyleClass;
use crate::glyph_raster::fixed_arithmetic::{divide_fixed, multiply_fixed, pixel_round};
use crate::glyph_raster::glyph_outline::RasterGlyphOutline;
use crate::glyph_raster::unscaled_glyph_source::UnscaledGlyphSource;

pub const CJK_BLUE_ACTIVE: u32 = 1;
pub const CJK_BLUE_TOP: u32 = 2;

#[derive(Clone, Copy, Debug, Default)]
pub struct CjkBlue {
    pub reference: BlueWidth,
    pub overshoot: BlueWidth,
    pub flags: u32,
}

#[derive(Clone, Debug, Default)]
pub struct CjkAxis {
    pub scale: i64,
    pub edge_distance_threshold: i64,
    pub blues: Vec<CjkBlue>,
    requested_scale: i64,
}

#[derive(Clone, Debug)]
pub struct CjkMetrics {
    pub units_per_em: i64,
    pub axes: [CjkAxis; 2],
}

fn find_blue_extremum(outline: &RasterGlyphOutline, is_top: bool) -> i64 {
    let mut has_best = false;
    let mut best_position = 0_i64;
    let mut last: i64 = -1;

    for &contour_end in &outline.contour_ends {
        let first = last + 1;

        last = i64::from(contour_end);
        if last <= first {
            continue;
        }

        for point in &outline.points[first as usize..=last as usize] {
            let is_better = !has_best || if is_top { point.y > best_position } else { point.y < best_position };
            if is_better {
                has_best = true;
                best_position = point.y;
            }
        }
    }

    best_position
}

fn compute_vertical_zone<S: UnscaledGlyphSource>(source: &S, blue_string: &BlueString) -> Option<CjkBlue> {
    let is_top = blue_string.properties & BLUE_CJK_TOP != 0;
    let mut fills: Vec<i64> = Vec::new();
    let mut flats: Vec<i64> = Vec::new();
    let mut is_fill = true;

    for token in blue_string.characters.split(' ').filter(|token| !token.is_empty()) {
        let cluster = match token.strip_prefix('|') {
            Some(remainder) => {
                is_fill = false;
                remainder
            }
            None => token,
        };
        let mut characters = cluster.chars();
        let (Some(character), None) = (characters.next(), characters.next()) else { continue };

        let glyph_index = source.glyph_index(u32::from(character));
        if glyph_index == 0 {
            continue;
        }
        let Ok(glyph) = source.unscaled_glyph(glyph_index) else { continue };
        if glyph.outline.points.len() <= 2 || !is_outline_well_formed(&glyph.outline) {
            continue;
        }

        let best_position = find_blue_extremum(&glyph.outline, is_top);

        if is_fill {
            fills.push(best_position);
        } else {
            flats.push(best_position);
        }
    }

    if fills.is_empty() && flats.is_empty() {
        return None;
    }

    sort_positions(&mut fills);
    sort_positions(&mut flats);

    let (mut reference, mut overshoot) = match (fills.get(fills.len() / 2), flats.get(flats.len() / 2)) {
        (Some(&fill), Some(&flat)) => (fill, flat),
        (Some(&fill), None) => (fill, fill),
        (None, Some(&flat)) => (flat, flat),
        (None, None) => return None,
    };

    if overshoot != reference && (is_top ^ (overshoot < reference)) {
        reference = (overshoot + reference) / 2;
        overshoot = reference;
    }

    Some(CjkBlue {
        reference: BlueWidth { font_units: reference, ..BlueWidth::default() },
        overshoot: BlueWidth { font_units: overshoot, ..BlueWidth::default() },
        flags: if is_top { CJK_BLUE_TOP } else { 0 },
    })
}

impl CjkAxis {
    fn scale(&mut self, scale: i64) {
        if self.requested_scale == scale {
            return;
        }

        self.requested_scale = scale;
        self.scale = scale;

        for blue in &mut self.blues {
            blue.reference.scaled = multiply_fixed(blue.reference.font_units, scale);
            blue.reference.fitted = blue.reference.scaled;
            blue.overshoot.scaled = multiply_fixed(blue.overshoot.font_units, scale);
            blue.overshoot.fitted = blue.overshoot.scaled;
            blue.flags &= !CJK_BLUE_ACTIVE;

            let dist = multiply_fixed(blue.reference.font_units - blue.overshoot.font_units, scale);

            if (-48..=48).contains(&dist) {
                blue.reference.fitted = pixel_round(blue.reference.scaled);

                let undershoot = divide_fixed(blue.reference.fitted, scale) - blue.overshoot.font_units;
                let scaled_undershoot = multiply_fixed(undershoot.abs(), scale);
                let magnitude = if scaled_undershoot < 32 { 0 } else { pixel_round(scaled_undershoot) };
                let zone_delta = if undershoot < 0 { -magnitude } else { magnitude };

                blue.overshoot.fitted = blue.reference.fitted - zone_delta;
                blue.flags |= CJK_BLUE_ACTIVE;
            }
        }
    }
}

impl CjkMetrics {
    pub fn initialize<S: UnscaledGlyphSource>(source: &S, style_class: &StyleClass, with_blue_zones: bool) -> Self {
        let units_per_em = i64::from(source.face_metrics().units_per_em);
        let [horizontal, vertical] = compute_standard_widths(source, style_class.script, units_per_em);
        let blues = if with_blue_zones {
            style_class
                .blue_stringset
                .iter()
                .filter_map(|blue_string| compute_vertical_zone(source, blue_string))
                .collect()
        } else {
            Vec::new()
        };

        Self {
            units_per_em,
            axes: [
                CjkAxis { edge_distance_threshold: horizontal.edge_distance_threshold, ..CjkAxis::default() },
                CjkAxis { edge_distance_threshold: vertical.edge_distance_threshold, blues, ..CjkAxis::default() },
            ],
        }
    }

    pub fn scale(&mut self, x_scale: i64, y_scale: i64) {
        let [horizontal, vertical] = &mut self.axes;

        horizontal.scale(x_scale);
        vertical.scale(y_scale);
    }
}
