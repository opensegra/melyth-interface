use std::collections::HashMap;

use crate::glyph_raster::autohint::light_autohinter::{HintedGlyph, LightAutohinter};
use crate::glyph_raster::fixed_arithmetic::{SixteenDotSixteen, TwentySixDotSix};
use crate::glyph_raster::font::true_type_face::TrueTypeFace;
use crate::glyph_raster::glyph_outline::OutlineBox;
use crate::glyph_raster::glyph_raster_error::GlyphRasterError;
use crate::glyph_raster::reference_gamma::gamma_corrected_coverage;
use crate::glyph_raster::smooth::outline_renderer::render_outline_coverage;
use crate::glyph_raster::unscaled_glyph_source::{SizeMetrics, UnscaledGlyphSource};

const OPTICAL_SIZE_TAG: [u8; 4] = *b"opsz";
const WEIGHT_TAG: [u8; 4] = *b"wght";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HintedGlyphMetrics {
    pub advance_26_6: TwentySixDotSix,
    pub lsb_delta_26_6: TwentySixDotSix,
    pub rsb_delta_26_6: TwentySixDotSix,
    pub control_box_26_6: OutlineBox,
}

impl HintedGlyphMetrics {
    fn of(hinted: &HintedGlyph) -> Self {
        Self {
            advance_26_6: hinted.advance_x,
            lsb_delta_26_6: hinted.lsb_delta,
            rsb_delta_26_6: hinted.rsb_delta,
            control_box_26_6: hinted.outline.control_box(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RenderedSize {
    pub size_26_6: TwentySixDotSix,
    pub weight: u16,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderedGlyph {
    pub metrics: HintedGlyphMetrics,
    pub bitmap_left_pixels: i64,
    pub bitmap_top_pixels: i64,
    pub width_pixels: usize,
    pub rows_pixels: usize,
    pub coverage: Vec<u8>,
}

pub struct InterfaceGlyphRenderer {
    face: TrueTypeFace,
    active_size: Option<RenderedSize>,
    sizeless_hinters: HashMap<u16, LightAutohinter>,
    hinters: HashMap<RenderedSize, LightAutohinter>,
}

fn fixed_from_design(design: f64) -> SixteenDotSixteen {
    (design * 65536.0).round() as SixteenDotSixteen
}

impl InterfaceGlyphRenderer {
    pub fn parse(font_bytes: &[u8]) -> Result<Self, GlyphRasterError> {
        let face = TrueTypeFace::parse(font_bytes)?;

        Ok(Self { face, active_size: None, sizeless_hinters: HashMap::new(), hinters: HashMap::new() })
    }

    pub fn glyph_index(&self, character: char) -> u32 {
        self.face.glyph_index(u32::from(character))
    }

    pub fn is_fixed_width(&self) -> bool {
        self.face.face_metrics().is_fixed_width
    }

    pub fn size_metrics(&mut self, size: RenderedSize) -> Result<SizeMetrics, GlyphRasterError> {
        self.activate_size(size)?;

        Ok(self.face.size_metrics())
    }

    pub fn measure_glyph(
        &mut self,
        glyph_index: u32,
        size: RenderedSize,
    ) -> Result<HintedGlyphMetrics, GlyphRasterError> {
        let hinted = self.hinted_glyph(glyph_index, size)?;

        Ok(HintedGlyphMetrics::of(&hinted))
    }

    pub fn render_glyph(&mut self, glyph_index: u32, size: RenderedSize) -> Result<RenderedGlyph, GlyphRasterError> {
        let hinted = self.hinted_glyph(glyph_index, size)?;
        let bitmap = render_outline_coverage(&hinted.outline)?;
        let coverage = bitmap.coverage.iter().map(|coverage| gamma_corrected_coverage(*coverage)).collect();

        Ok(RenderedGlyph {
            metrics: HintedGlyphMetrics::of(&hinted),
            bitmap_left_pixels: bitmap.left,
            bitmap_top_pixels: bitmap.top,
            width_pixels: bitmap.width,
            rows_pixels: bitmap.rows,
            coverage,
        })
    }

    fn hinted_glyph(&mut self, glyph_index: u32, size: RenderedSize) -> Result<HintedGlyph, GlyphRasterError> {
        self.activate_size(size)?;
        if !self.hinters.contains_key(&size) {
            let hinter = match self.sizeless_hinters.get(&size.weight) {
                Some(sizeless) => sizeless.clone(),
                None => {
                    let sizeless = LightAutohinter::new(&self.face)?;

                    self.sizeless_hinters.insert(size.weight, sizeless.clone());

                    sizeless
                }
            };

            self.hinters.insert(size, hinter);
        }

        let Some(hinter) = self.hinters.get_mut(&size) else {
            return Err(GlyphRasterError::RenderFailed { reason: "the size's autohinter was not kept" });
        };

        hinter.load_glyph(&self.face, glyph_index)
    }

    fn design_coordinates_for(&self, size: RenderedSize) -> Vec<SixteenDotSixteen> {
        let size_pixels = size.size_26_6 as f64 / 64.0;

        self.face
            .variation_axes()
            .iter()
            .map(|axis| {
                let wanted = match axis.tag {
                    OPTICAL_SIZE_TAG => fixed_from_design(size_pixels),
                    WEIGHT_TAG => fixed_from_design(f64::from(size.weight)),
                    _ => axis.default,
                };

                wanted.clamp(axis.minimum, axis.maximum)
            })
            .collect()
    }

    fn activate_size(&mut self, size: RenderedSize) -> Result<(), GlyphRasterError> {
        if self.active_size == Some(size) {
            return Ok(());
        }

        self.face.set_char_size(size.size_26_6);
        if !self.face.variation_axes().is_empty() {
            let design = self.design_coordinates_for(size);

            self.face.set_design_coordinates(&design)?;
        }

        self.active_size = Some(size);

        Ok(())
    }
}
