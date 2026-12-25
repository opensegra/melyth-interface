use super::glyph_hints::{Dimension, GlyphHints};
use super::latin_segments::{compute_segments, link_segments, scale_by_units_per_em};
use super::outline_geometry::is_outline_well_formed;
use super::script_classes::ScriptClass;
use crate::glyph_raster::unscaled_glyph_source::UnscaledGlyphSource;

const MAX_STEM_WIDTHS: usize = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlueWidth {
    pub font_units: i64,
    pub scaled: i64,
    pub fitted: i64,
}

#[derive(Clone, Debug, Default)]
pub struct AxisStemWidths {
    pub widths_font_units: Vec<i64>,
    pub edge_distance_threshold: i64,
}

pub fn sort_positions(positions: &mut [i64]) {
    for index in 1..positions.len() {
        let mut current = index;
        while current > 0 && positions[current] < positions[current - 1] {
            positions.swap(current, current - 1);
            current -= 1;
        }
    }
}

fn sort_and_quantize_widths(widths: &mut Vec<i64>, threshold: i64) {
    if widths.len() == 1 {
        return;
    }
    if widths.is_empty() {
        widths.push(0);
        return;
    }

    sort_positions(widths);

    let count = widths.len();
    let mut cluster_start = 0_usize;
    let mut cluster_value = widths[0];
    let mut index = 1_usize;

    while index < count {
        if widths[index] - cluster_value > threshold || index == count - 1 {
            let mut sum = 0_i64;

            if widths[index] - cluster_value <= threshold && index == count - 1 {
                index += 1;
            }

            for width in &mut widths[cluster_start..index] {
                sum += *width;
                *width = 0;
            }

            widths[cluster_start] = sum / index as i64;

            if index < count - 1 {
                cluster_start = index + 1;
                cluster_value = widths[cluster_start];
            }
        }

        index += 1;
    }

    let kept: Vec<i64> = widths[1..].iter().copied().filter(|&width| width != 0).collect();

    widths.truncate(1);
    widths.extend(kept);
}

fn find_standard_glyph<S: UnscaledGlyphSource>(source: &S, script: &ScriptClass) -> u32 {
    for cluster in script.standard_characters.split(' ').filter(|cluster| !cluster.is_empty()) {
        let mut characters = cluster.chars();
        let (Some(character), None) = (characters.next(), characters.next()) else { continue };

        let glyph_index = source.glyph_index(u32::from(character));

        if glyph_index != 0 {
            return glyph_index;
        }
    }

    0
}

fn measure_stem_widths<S: UnscaledGlyphSource>(source: &S, script: &ScriptClass, units_per_em: i64) -> [Vec<i64>; 2] {
    let mut measured: [Vec<i64>; 2] = [Vec::new(), Vec::new()];
    let glyph_index = find_standard_glyph(source, script);
    if glyph_index == 0 {
        return measured;
    }
    let Ok(glyph) = source.unscaled_glyph(glyph_index) else { return measured };
    if glyph.outline.points.is_empty() || !is_outline_well_formed(&glyph.outline) {
        return measured;
    }

    let mut hints = GlyphHints::with_scales(0, 0);

    hints.reload(&glyph.outline, units_per_em);
    for dimension in [Dimension::Horizontal, Dimension::Vertical] {
        compute_segments(&mut hints, dimension, units_per_em);
        link_segments(&mut hints, dimension, &[], units_per_em);

        let segments = &hints.axes[dimension.index()].segments;
        let widths = &mut measured[dimension.index()];

        for (index, segment) in segments.iter().enumerate() {
            let Some(link) = segment.link else { continue };
            if segments[link].link == Some(index) && link > index {
                let distance = (i64::from(segment.position) - i64::from(segments[link].position)).abs();
                if widths.len() < MAX_STEM_WIDTHS {
                    widths.push(distance);
                }
            }
        }

        sort_and_quantize_widths(widths, units_per_em / 100);
    }

    measured
}

pub fn compute_standard_widths<S: UnscaledGlyphSource>(
    source: &S,
    script: &ScriptClass,
    units_per_em: i64,
) -> [AxisStemWidths; 2] {
    measure_stem_widths(source, script, units_per_em).map(|widths_font_units| {
        let standard_width =
            widths_font_units.first().copied().unwrap_or_else(|| scale_by_units_per_em(50, units_per_em));

        AxisStemWidths { edge_distance_threshold: standard_width / 5, widths_font_units }
    })
}
