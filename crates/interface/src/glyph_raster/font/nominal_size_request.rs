use crate::glyph_raster::fixed_arithmetic::{
    TwentySixDotSix, divide_fixed, multiply_fixed, pixel_ceil, pixel_floor, pixel_round,
};
use crate::glyph_raster::unscaled_glyph_source::{FaceMetricsUnits, SizeMetrics};

const MINIMUM_CHARACTER_SIZE_26_6: TwentySixDotSix = 64;
const POINTS_PER_INCH: i64 = 72;

pub fn request_nominal_size(
    face_metrics: &FaceMetricsUnits,
    size_metrics: &mut SizeMetrics,
    character_height_26_6: TwentySixDotSix,
) {
    let character_size = character_height_26_6.max(MINIMUM_CHARACTER_SIZE_26_6);
    let scaled_size = character_size.wrapping_mul(POINTS_PER_INCH).wrapping_add(36) / POINTS_PER_INCH;
    let units_per_em = i64::from(face_metrics.units_per_em);

    size_metrics.y_scale = divide_fixed(scaled_size, units_per_em);
    size_metrics.x_scale = divide_fixed(scaled_size, units_per_em);

    let ppem = scaled_size.wrapping_add(32) >> 6;
    if ppem > i64::from(u16::MAX) {
        return;
    }

    size_metrics.x_ppem = ppem as u16;
    size_metrics.y_ppem = ppem as u16;
    recompute_scaled_metrics(face_metrics, size_metrics);
}

fn recompute_scaled_metrics(face_metrics: &FaceMetricsUnits, size_metrics: &mut SizeMetrics) {
    size_metrics.ascender = pixel_ceil(multiply_fixed(i64::from(face_metrics.ascender), size_metrics.y_scale));
    size_metrics.descender = pixel_floor(multiply_fixed(i64::from(face_metrics.descender), size_metrics.y_scale));
    size_metrics.height = pixel_round(multiply_fixed(i64::from(face_metrics.height), size_metrics.y_scale));
    size_metrics.max_advance =
        pixel_round(multiply_fixed(i64::from(face_metrics.max_advance_width), size_metrics.x_scale));
}
