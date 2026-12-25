use crate::glyph_raster::fixed_arithmetic::{SixteenDotSixteen, TwentySixDotSix};
use crate::glyph_raster::glyph_raster_error::GlyphRasterError;
use crate::glyph_raster::unscaled_glyph_source::{FaceMetricsUnits, SizeMetrics};

use super::character_map::UnicodeCharacterMap;
use super::font_variation::{BlendChange, FontVariation};
use super::glyph_locations::GlyphLocations;
use super::nominal_size_request::request_nominal_size;
use super::sfnt_header::{Os2Metrics, SfntHeader};
use super::sfnt_table_directory::SfntTableDirectory;
use super::variation_axes::VariationAxis;

#[derive(Clone, Debug)]
pub struct TrueTypeFace {
    pub font_bytes: Vec<u8>,
    pub header: SfntHeader,
    pub os2: Option<Os2Metrics>,
    pub glyph_count: u32,
    pub locations: GlyphLocations,
    pub variation: Option<FontVariation>,
    pub character_map: Option<UnicodeCharacterMap>,
    pub face_metrics: FaceMetricsUnits,
    pub size_metrics: SizeMetrics,
}

impl TrueTypeFace {
    pub fn parse(font_bytes: &[u8]) -> Result<Self, GlyphRasterError> {
        let directory = SfntTableDirectory::read(font_bytes)?;
        let header = SfntHeader::read(font_bytes, &directory)?;
        let mut glyph_count = u32::from(header.maxp_glyph_count);
        let locations =
            GlyphLocations::read(font_bytes, &directory, header.index_to_location_format, &mut glyph_count)?;
        let variation = FontVariation::read(font_bytes, &directory, &header)?;

        let mut face = Self {
            os2: header.os2,
            face_metrics: header.face_metrics(),
            character_map: UnicodeCharacterMap::select(font_bytes, &directory),
            font_bytes: font_bytes.to_vec(),
            header,
            glyph_count,
            locations,
            variation,
            size_metrics: SizeMetrics::default(),
        };

        face.apply_metrics_variations();

        Ok(face)
    }

    pub fn variation_axes(&self) -> &[VariationAxis] {
        self.variation.as_ref().map_or(&[], FontVariation::axes)
    }

    pub fn set_design_coordinates(&mut self, design: &[SixteenDotSixteen]) -> Result<(), GlyphRasterError> {
        let variation = self.variation.as_mut().ok_or(GlyphRasterError::FontRejected {
            reason: "it has no variation axes, so design coordinates cannot be set",
        })?;

        let change = variation.set_design_coordinates(&self.font_bytes, design)?;

        if change == BlendChange::Changed {
            self.apply_metrics_variations();
        }

        Ok(())
    }

    pub fn normalized_coordinates(&self) -> &[SixteenDotSixteen] {
        match &self.variation {
            Some(variation) => variation.reported_normalized_coordinates(),
            None => &[],
        }
    }

    pub fn set_char_size(&mut self, height_26_6: TwentySixDotSix) {
        request_nominal_size(&self.face_metrics, &mut self.size_metrics, height_26_6);
    }

    fn apply_metrics_variations(&mut self) {
        if let Some(variation) = &self.variation {
            variation.apply_metrics_variations(&self.font_bytes, &mut self.face_metrics, &mut self.os2);
        }
    }
}
