use crate::glyph_raster::fixed_arithmetic::{FIXED_ONE, SixteenDotSixteen};
use crate::glyph_raster::glyph_raster_error::GlyphRasterError;
use crate::glyph_raster::unscaled_glyph_source::FaceMetricsUnits;

use super::glyph_variations::GlyphVariationTable;
use super::metrics_variations::{AdvanceVariationTable, MetricsValueVariations};
use super::sfnt_header::{Os2Metrics, SfntHeader};
use super::sfnt_table_directory::{SfntTableDirectory, TAG_HVAR, TAG_VVAR};
use super::variation_axes::{
    AxisVariationTable, VariationAxis, normalize_design_coordinates, read_axis_variation_table, read_variation_axes,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdvanceDirection {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendChange {
    Unchanged,
    Changed,
}

#[derive(Clone, Debug)]
pub struct FontVariation {
    axes: Vec<VariationAxis>,
    axis_variations: Option<AxisVariationTable>,
    pub glyph_variations: Option<GlyphVariationTable>,
    pub horizontal_advance_variations: Option<AdvanceVariationTable>,
    pub vertical_advance_variations: Option<AdvanceVariationTable>,
    metrics_value_variations: Option<MetricsValueVariations>,
    design_coordinates: Vec<SixteenDotSixteen>,
    normalized_coordinates: Vec<SixteenDotSixteen>,
    inactive_coordinates: Vec<SixteenDotSixteen>,
    pub is_blend_active: bool,
    pub is_variation: bool,
}

impl FontVariation {
    pub fn read(
        font_bytes: &[u8],
        directory: &SfntTableDirectory,
        header: &SfntHeader,
    ) -> Result<Option<Self>, GlyphRasterError> {
        let Some(axes) = read_variation_axes(font_bytes, directory) else {
            return Ok(None);
        };

        let axis_count = axes.len();
        let mut variation = Self {
            axis_variations: read_axis_variation_table(font_bytes, directory, axis_count),
            glyph_variations: GlyphVariationTable::read(font_bytes, directory, axis_count)?,
            horizontal_advance_variations: AdvanceVariationTable::read(font_bytes, directory, TAG_HVAR, axis_count),
            vertical_advance_variations: header
                .vertical
                .as_ref()
                .and_then(|_| AdvanceVariationTable::read(font_bytes, directory, TAG_VVAR, axis_count)),
            metrics_value_variations: MetricsValueVariations::read(font_bytes, directory, axis_count, header.os2),
            design_coordinates: axes.iter().map(|axis| axis.default).collect(),
            normalized_coordinates: Vec::new(),
            inactive_coordinates: vec![0; axis_count],
            is_blend_active: false,
            is_variation: false,
            axes,
        };

        variation.normalized_coordinates = normalize_design_coordinates(
            font_bytes,
            &variation.axes,
            variation.axis_variations.as_ref(),
            &variation.design_coordinates,
            0,
        );
        variation.is_blend_active = true;

        Ok(Some(variation))
    }

    pub fn axes(&self) -> &[VariationAxis] {
        &self.axes
    }

    pub fn active_normalized_coordinates(&self) -> &[SixteenDotSixteen] {
        &self.normalized_coordinates
    }

    pub fn reported_normalized_coordinates(&self) -> &[SixteenDotSixteen] {
        if self.is_blend_active { &self.normalized_coordinates } else { &self.inactive_coordinates }
    }

    pub fn vary_advance(&self, font_bytes: &[u8], direction: AdvanceDirection, glyph_index: u32, advance: u16) -> u16 {
        let table = match direction {
            AdvanceDirection::Horizontal => &self.horizontal_advance_variations,
            AdvanceDirection::Vertical => &self.vertical_advance_variations,
        };
        let Some(table) = table.as_ref().filter(|_| self.is_blend_active) else {
            return advance;
        };

        table.adjust_advance(font_bytes, &self.normalized_coordinates, glyph_index, i32::from(advance)) as u16
    }

    pub fn set_design_coordinates(
        &mut self,
        font_bytes: &[u8],
        design: &[SixteenDotSixteen],
    ) -> Result<BlendChange, GlyphRasterError> {
        let change = self.update_blend(font_bytes, design)?;

        self.is_variation = !design.is_empty();

        Ok(change)
    }

    fn update_blend(
        &mut self,
        font_bytes: &[u8],
        design: &[SixteenDotSixteen],
    ) -> Result<BlendChange, GlyphRasterError> {
        let coordinate_count = design.len().min(self.axes.len());
        let wanted = design
            .iter()
            .take(coordinate_count)
            .copied()
            .chain(self.axes.iter().skip(coordinate_count).map(|axis| axis.default));
        let mut has_difference = false;

        for (current, wanted) in self.design_coordinates.iter_mut().zip(wanted) {
            if *current != wanted {
                *current = wanted;
                has_difference = true;
            }
        }

        if !has_difference {
            return Ok(BlendChange::Unchanged);
        }

        let normalized = normalize_design_coordinates(
            font_bytes,
            &self.axes,
            self.axis_variations.as_ref(),
            &self.design_coordinates,
            coordinate_count,
        );

        self.is_blend_active = false;
        if normalized.iter().any(|&coordinate| !(-FIXED_ONE..=FIXED_ONE).contains(&coordinate)) {
            return Err(GlyphRasterError::MalformedTable {
                table: "avar",
                reason: "it maps a design coordinate outside the normalized range -1 to 1",
            });
        }

        self.is_blend_active = true;
        if normalized == self.normalized_coordinates {
            return Ok(BlendChange::Unchanged);
        }

        self.normalized_coordinates = normalized;

        Ok(BlendChange::Changed)
    }

    pub fn apply_metrics_variations(
        &self,
        font_bytes: &[u8],
        face_metrics: &mut FaceMetricsUnits,
        os2: &mut Option<Os2Metrics>,
    ) {
        if let Some(metrics_value_variations) = &self.metrics_value_variations {
            metrics_value_variations.apply(font_bytes, &self.normalized_coordinates, face_metrics, os2);
        }
    }
}
