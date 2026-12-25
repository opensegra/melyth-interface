use crate::glyph_raster::fixed_arithmetic::{FIXED_ONE, divide_fixed};
use crate::glyph_raster::glyph_outline::RasterGlyphOutline;
use crate::glyph_raster::unscaled_glyph_source::UnscaledGlyphMetrics;

use super::phantom_points::PhantomPoints;
use super::true_type_face::TrueTypeFace;

pub fn check_outline(outline: &RasterGlyphOutline) -> Option<()> {
    let point_count = outline.points.len();
    let contour_count = outline.contour_ends.len();
    if point_count == 0 && contour_count == 0 {
        return Some(());
    }
    if point_count == 0 || contour_count == 0 {
        return None;
    }

    let mut previous_end: i64 = -1;

    for &end in &outline.contour_ends {
        let end = i64::from(end);
        if end <= previous_end || end >= point_count as i64 {
            return None;
        }

        previous_end = end;
    }

    (previous_end == point_count as i64 - 1).then_some(())
}

pub fn compute_unscaled_metrics(
    face: &TrueTypeFace,
    outline: &RasterGlyphOutline,
    phantom: &PhantomPoints,
    linear_advance: i32,
) -> UnscaledGlyphMetrics {
    let bounds = outline.control_box();
    let horizontal_advance = phantom.horizontal_advance.x.wrapping_sub(phantom.horizontal_origin.x);

    let has_vertical_metrics =
        face.header.vertical.as_ref().is_some_and(|vertical| vertical.header.long_metrics_count > 0);
    let (top_bearing, vertical_advance) = if has_vertical_metrics {
        let top_y = phantom.vertical_origin.y;
        let bottom_y = phantom.vertical_advance.y;
        let top_bearing = i64::from(divide_fixed(top_y.wrapping_sub(bounds.y_max), FIXED_ONE) as i16);
        let vertical_advance =
            if top_y <= bottom_y { 0 } else { i64::from(divide_fixed(top_y.wrapping_sub(bottom_y), FIXED_ONE) as u16) };

        (top_bearing, vertical_advance)
    } else {
        let height = i64::from(divide_fixed(bounds.y_max.wrapping_sub(bounds.y_min), FIXED_ONE) as i16);
        let vertical_advance = match face.os2 {
            Some(os2) => i64::from(os2.typo_ascender) - i64::from(os2.typo_descender),
            None => {
                let horizontal = face.header.horizontal.header;
                i64::from(horizontal.ascender) - i64::from(horizontal.descender)
            }
        };

        ((vertical_advance - height) / 2, vertical_advance)
    };

    UnscaledGlyphMetrics {
        horizontal_advance,
        vertical_advance,
        horizontal_bearing_x: bounds.x_min,
        horizontal_bearing_y: bounds.y_max,
        vertical_bearing_x: bounds.x_min.wrapping_sub(horizontal_advance / 2),
        vertical_bearing_y: top_bearing,
        linear_horizontal_advance: i64::from(linear_advance),
        linear_vertical_advance: vertical_advance,
    }
}
