use super::cjk_edge_hinting::apply_cjk_hints;
use super::face_globals::{FaceGlobals, WritingSystemMetrics};
use super::glyph_hints::GlyphHints;
use super::latin_edge_hinting::apply_latin_hints;
use super::outline_geometry::is_outline_well_formed;
use crate::glyph_raster::fixed_arithmetic::{multiply_divide, multiply_fixed, pixel_round};
use crate::glyph_raster::glyph_outline::RasterGlyphOutline;
use crate::glyph_raster::glyph_raster_error::GlyphRasterError;
use crate::glyph_raster::unscaled_glyph_source::UnscaledGlyphSource;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HintedGlyph {
    pub outline: RasterGlyphOutline,
    pub advance_x: i64,
    pub linear_horizontal_advance: i64,
    pub lsb_delta: i64,
    pub rsb_delta: i64,
}

#[derive(Clone, Debug)]
pub struct LightAutohinter {
    globals: FaceGlobals,
}

fn load_unscaled_glyph<S: UnscaledGlyphSource>(
    source: &S,
    glyph_index: u32,
    x_scale: i64,
) -> Result<HintedGlyph, GlyphRasterError> {
    let glyph = source.unscaled_glyph(glyph_index)?;

    Ok(HintedGlyph {
        outline: glyph.outline,
        advance_x: glyph.metrics.horizontal_advance,
        linear_horizontal_advance: multiply_divide(glyph.metrics.linear_horizontal_advance, x_scale, 64),
        lsb_delta: 0,
        rsb_delta: 0,
    })
}

impl LightAutohinter {
    pub fn new<S: UnscaledGlyphSource>(source: &S) -> Result<Self, GlyphRasterError> {
        Ok(Self { globals: FaceGlobals::new(source) })
    }

    pub fn load_glyph<S: UnscaledGlyphSource>(
        &mut self,
        source: &S,
        glyph_index: u32,
    ) -> Result<HintedGlyph, GlyphRasterError> {
        let size = source.size_metrics();
        if size.x_ppem == 0 || size.y_ppem == 0 {
            return load_unscaled_glyph(source, glyph_index, size.x_scale);
        }

        let units_per_em = i64::from(source.face_metrics().units_per_em);
        let (metrics, is_nonbase) = self.globals.metrics_for_glyph(source, glyph_index)?;
        let top_to_bottom_hinting = metrics.style_class.script.top_to_bottom_hinting;
        let mut hints = match &mut metrics.system {
            WritingSystemMetrics::Latin(latin) => {
                latin.scale(size.x_scale, size.y_scale);
                GlyphHints::with_scales(latin.horizontal_scale, latin.vertical_scale)
            }
            WritingSystemMetrics::Cjk(cjk) => {
                cjk.scale(size.x_scale, size.y_scale);
                GlyphHints::with_scales(cjk.axes[0].scale, cjk.axes[1].scale)
            }
            WritingSystemMetrics::Unhinted => GlyphHints::with_scales(size.x_scale, size.y_scale),
        };
        let glyph = source.unscaled_glyph(glyph_index)?;
        if !is_outline_well_formed(&glyph.outline) {
            return Err(GlyphRasterError::GlyphMalformed {
                glyph_index,
                reason: "the outline's contours do not cover its points",
            });
        }

        let mut outline = glyph.outline;
        let unrounded_right = multiply_fixed(glyph.metrics.horizontal_advance, hints.x_scale);
        let (right, rsb_delta) = if outline.points.is_empty() {
            (unrounded_right, 0)
        } else {
            match &metrics.system {
                WritingSystemMetrics::Latin(latin) => {
                    apply_latin_hints(&mut hints, &mut outline, latin, top_to_bottom_hinting, is_nonbase);
                }
                WritingSystemMetrics::Cjk(cjk) => apply_cjk_hints(&mut hints, &mut outline, cjk),
                WritingSystemMetrics::Unhinted => {
                    hints.reload(&outline, units_per_em);
                    hints.save(&mut outline);
                }
            }

            let right = pixel_round(unrounded_right);

            (right, right - unrounded_right)
        };
        let advance = if glyph.metrics.horizontal_advance != 0 { right } else { 0 };

        Ok(HintedGlyph {
            outline,
            advance_x: pixel_round(advance),
            linear_horizontal_advance: multiply_divide(glyph.metrics.linear_horizontal_advance, size.x_scale, 64),
            lsb_delta: 0,
            rsb_delta,
        })
    }
}
