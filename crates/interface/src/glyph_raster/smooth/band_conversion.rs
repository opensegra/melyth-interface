use crate::glyph_raster::glyph_outline::{OutlineBox, RasterGlyphOutline};
use crate::glyph_raster::glyph_raster_error::GlyphRasterError;
use crate::glyph_raster::smooth::cell_rasteriser::{CELL_POOL_CAPACITY, CellRasteriser, RasterStop};
use crate::glyph_raster::smooth::coverage_sweep::{
    CoveragePlane, select_fill_rule, sweep_into_bitmap, sweep_oversampled_spans,
};

const BAND_EDGE_STACK_LENGTH: usize = 32;
const INVALID_OUTLINE_REASON: &str =
    "the outline's contours or point tags are malformed, so load the glyph again from its font";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellSweep {
    Bitmap,
    OversampledSpans { clip_box: OutlineBox },
}

pub fn render_outline_cells(
    outline: &RasterGlyphOutline,
    plane: &mut CoveragePlane<'_>,
    sweep: CellSweep,
) -> Result<(), GlyphRasterError> {
    let Some(&last_contour_end) = outline.contour_ends.last() else {
        return Ok(());
    };
    if outline.points.is_empty() {
        return Ok(());
    }
    if outline.points.len() != usize::from(last_contour_end) + 1 {
        return Err(GlyphRasterError::RenderFailed { reason: INVALID_OUTLINE_REASON });
    }

    let control_box = match sweep {
        CellSweep::Bitmap => {
            if plane.pitch == 0 || plane.rows == 0 {
                return Ok(());
            }

            OutlineBox { x_min: 0, y_min: 0, x_max: plane.pitch as i64, y_max: plane.rows as i64 }
        }
        CellSweep::OversampledSpans { clip_box } => clip_box,
    };
    if control_box.x_min >= control_box.x_max || control_box.y_min >= control_box.y_max {
        return Ok(());
    }

    convert_glyph(outline, plane, sweep, control_box)
}

fn convert_glyph(
    outline: &RasterGlyphOutline,
    plane: &mut CoveragePlane<'_>,
    sweep: CellSweep,
    control_box: OutlineBox,
) -> Result<(), GlyphRasterError> {
    let mut rasteriser = CellRasteriser::new();
    let fill_rule = select_fill_rule(outline.flags);
    let x_min = control_box.x_min as i32;
    let x_max = control_box.x_max as i32;
    let y_min = control_box.y_min as i32;
    let y_max = control_box.y_max as i32;
    let mut band_height = (control_box.y_max - control_box.y_min) as usize;
    let mut band_divisor = CELL_POOL_CAPACITY / 8;

    if band_height > band_divisor {
        band_divisor = band_height.div_ceil(band_divisor);
        band_height = band_height.div_ceil(band_divisor);
    }

    let mut y = y_min;

    while y < y_max {
        let min_ey = y;

        y = y.wrapping_add(band_height as i32);

        let max_ey = y.min(y_max);
        let mut band_edges = [0_i32; BAND_EDGE_STACK_LENGTH];

        band_edges[0] = x_max;
        band_edges[1] = x_min;

        let mut band = 0_usize;

        loop {
            rasteriser.begin_band(band_edges[band + 1], band_edges[band], min_ey, max_ey);
            match rasteriser.decompose_outline(outline) {
                Ok(()) => {
                    match sweep {
                        CellSweep::Bitmap => sweep_into_bitmap(&rasteriser, fill_rule, plane),
                        CellSweep::OversampledSpans { .. } => sweep_oversampled_spans(&rasteriser, fill_rule, plane),
                    }

                    if band == 0 {
                        break;
                    }

                    band -= 1;
                    continue;
                }
                Err(RasterStop::InvalidOutline) => {
                    return Err(GlyphRasterError::RenderFailed { reason: INVALID_OUTLINE_REASON });
                }
                Err(RasterStop::CellPoolOverflow) => {}
            }

            let half_width = (band_edges[band] - band_edges[band + 1]) >> 1;
            if half_width == 0 {
                return Err(GlyphRasterError::RenderFailed {
                    reason: "the outline needs more coverage cells than the rasteriser holds for a one-pixel band, so simplify the outline",
                });
            }

            band += 1;
            band_edges[band + 1] = band_edges[band];
            band_edges[band] += half_width;
        }
    }

    Ok(())
}
