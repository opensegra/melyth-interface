use crate::glyph_raster::glyph_outline::{OutlineBox, RasterGlyphOutline};
use crate::glyph_raster::glyph_raster_error::GlyphRasterError;
use crate::glyph_raster::smooth::band_conversion::{CellSweep, render_outline_cells};
use crate::glyph_raster::smooth::bitmap_placement::preset_coverage_bitmap;
use crate::glyph_raster::smooth::coverage_bitmap::CoverageBitmap;
use crate::glyph_raster::smooth::coverage_sweep::{CoveragePlane, OVERSAMPLING_SCALE};

const OVERLAP_OUTLINE_FLAG: u32 = 0x40;
const SPAN_COORDINATE_LIMIT: usize = 0x7FFF;

pub fn render_outline_coverage(outline: &RasterGlyphOutline) -> Result<CoverageBitmap, GlyphRasterError> {
    if outline.tags.len() != outline.points.len() {
        return Err(GlyphRasterError::RenderFailed {
            reason: "the outline has a different number of point tags than points, so load the glyph again from its font",
        });
    }

    let mut bitmap = preset_coverage_bitmap(outline)?;
    if bitmap.rows == 0 || bitmap.width == 0 {
        return Ok(bitmap);
    }

    let x_shift = 64 * -bitmap.left;
    let y_shift = 64 * -bitmap.top + 64 * bitmap.rows as i64;
    let mut shifted_outline = outline.clone();

    shifted_outline.translate(x_shift, y_shift);

    let mut plane = CoveragePlane { coverage: &mut bitmap.coverage, pitch: bitmap.width, rows: bitmap.rows };

    if shifted_outline.flags & OVERLAP_OUTLINE_FLAG != 0 {
        render_overlapping_outline(&mut shifted_outline, &mut plane)?;
    } else {
        render_outline_cells(&shifted_outline, &mut plane, CellSweep::Bitmap)?;
    }

    Ok(bitmap)
}

fn render_overlapping_outline(
    outline: &mut RasterGlyphOutline,
    plane: &mut CoveragePlane<'_>,
) -> Result<(), GlyphRasterError> {
    let scale = OVERSAMPLING_SCALE as usize;
    if plane.pitch * scale > SPAN_COORDINATE_LIMIT {
        return Err(GlyphRasterError::RenderFailed {
            reason: "an overlapping outline wider than 8,191 pixels cannot be oversampled, so render it at a smaller size",
        });
    }

    for point in &mut outline.points {
        point.x = point.x.wrapping_mul(i64::from(OVERSAMPLING_SCALE));
        point.y = point.y.wrapping_mul(i64::from(OVERSAMPLING_SCALE));
    }

    let clip_box =
        OutlineBox { x_min: 0, y_min: 0, x_max: (plane.pitch * scale) as i64, y_max: (plane.rows * scale) as i64 };

    render_outline_cells(outline, plane, CellSweep::OversampledSpans { clip_box })
}
