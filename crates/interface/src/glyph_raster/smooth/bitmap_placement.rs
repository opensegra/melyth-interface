use crate::glyph_raster::glyph_outline::{OutlineBox, RasterGlyphOutline};
use crate::glyph_raster::glyph_raster_error::GlyphRasterError;
use crate::glyph_raster::smooth::coverage_bitmap::CoverageBitmap;

const PIXEL_BOX_MINIMUM: i64 = -0x8000;
const PIXEL_BOX_MAXIMUM: i64 = 0x7FFF;

pub fn preset_coverage_bitmap(outline: &RasterGlyphOutline) -> Result<CoverageBitmap, GlyphRasterError> {
    let control_box = outline.control_box();

    let mut pixel_box = OutlineBox {
        x_min: control_box.x_min >> 6,
        y_min: control_box.y_min >> 6,
        x_max: control_box.x_max >> 6,
        y_max: control_box.y_max >> 6,
    };
    let remainder_box = OutlineBox {
        x_min: control_box.x_min & 63,
        y_min: control_box.y_min & 63,
        x_max: control_box.x_max & 63,
        y_max: control_box.y_max & 63,
    };

    pixel_box.x_min += remainder_box.x_min >> 6;
    pixel_box.y_min += remainder_box.y_min >> 6;
    pixel_box.x_max += (remainder_box.x_max + 63) >> 6;
    pixel_box.y_max += (remainder_box.y_max + 63) >> 6;

    let width_pixels = pixel_box.x_max - pixel_box.x_min;
    let height_pixels = pixel_box.y_max - pixel_box.y_min;

    if pixel_box.x_min < PIXEL_BOX_MINIMUM
        || pixel_box.x_max > PIXEL_BOX_MAXIMUM
        || pixel_box.y_min < PIXEL_BOX_MINIMUM
        || pixel_box.y_max > PIXEL_BOX_MAXIMUM
    {
        return Err(GlyphRasterError::RenderFailed {
            reason: "the glyph's bitmap would reach past 32,767 pixels from the origin, so render it at a smaller size",
        });
    }

    let width = width_pixels as usize;
    let rows = height_pixels as usize;

    Ok(CoverageBitmap {
        left: i64::from(pixel_box.x_min as i32),
        top: i64::from(pixel_box.y_max as i32),
        width,
        rows,
        coverage: vec![0; width * rows],
    })
}
