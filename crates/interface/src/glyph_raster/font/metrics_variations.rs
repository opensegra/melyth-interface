use crate::glyph_raster::fixed_arithmetic::SixteenDotSixteen;
use crate::glyph_raster::unscaled_glyph_source::FaceMetricsUnits;

use super::font_frame::FontFrame;
use super::item_variation_store::{DeltaSetIndexMap, ItemVariationStore};
use super::sfnt_header::Os2Metrics;
use super::sfnt_table_directory::{SfntTableDirectory, TAG_MVAR};

const MVAR_VALUE_RECORD_SIZE: usize = 8;
const MVAR_TAG_HORIZONTAL_ASCENDER: u32 = u32::from_be_bytes(*b"hasc");
const MVAR_TAG_HORIZONTAL_DESCENDER: u32 = u32::from_be_bytes(*b"hdsc");
const MVAR_TAG_HORIZONTAL_LINE_GAP: u32 = u32::from_be_bytes(*b"hlgp");

#[derive(Clone, Debug, Default)]
pub struct AdvanceVariationTable {
    item_store: ItemVariationStore,
    advance_map: Option<DeltaSetIndexMap>,
}

impl AdvanceVariationTable {
    pub fn read(font_bytes: &[u8], directory: &SfntTableDirectory, table_tag: u32, axis_count: usize) -> Option<Self> {
        let range = directory.find(table_tag)?;
        let mut frame = FontFrame::starting_at(font_bytes, range.start)?;
        let major_version = frame.read_u16()?;

        frame.skip(2)?;
        if major_version != 1 {
            return None;
        }

        let store_offset = frame.read_u32()? as usize;
        let advance_map_offset = frame.read_u32()? as usize;

        let item_store = ItemVariationStore::read(font_bytes, range.start + store_offset, axis_count)?;
        let advance_map = if advance_map_offset == 0 {
            None
        } else {
            Some(DeltaSetIndexMap::read(font_bytes, range.start + advance_map_offset, &item_store, range.len())?)
        };

        Some(Self { item_store, advance_map })
    }

    pub fn adjust_advance(
        &self,
        font_bytes: &[u8],
        normalized_coordinates: &[SixteenDotSixteen],
        glyph_index: u32,
        advance: i32,
    ) -> i32 {
        let (outer_index, inner_index) =
            self.advance_map.as_ref().and_then(|map| map.indices_for(glyph_index)).unwrap_or((0, glyph_index));
        let delta = self.item_store.item_delta(font_bytes, normalized_coordinates, outer_index, inner_index);

        advance.wrapping_add(delta)
    }
}

#[derive(Clone, Copy, Debug)]
enum LineMetricTarget {
    Ascender,
    Descender,
    LineGap,
}

#[derive(Clone, Copy, Debug)]
struct LineMetricRecord {
    target: LineMetricTarget,
    outer_index: u32,
    inner_index: u32,
    unmodified: i16,
}

#[derive(Clone, Debug, Default)]
pub struct MetricsValueVariations {
    item_store: ItemVariationStore,
    line_metric_records: Vec<LineMetricRecord>,
}

impl MetricsValueVariations {
    pub fn read(
        font_bytes: &[u8],
        directory: &SfntTableDirectory,
        axis_count: usize,
        os2: Option<Os2Metrics>,
    ) -> Option<Self> {
        let range = directory.find(TAG_MVAR)?;
        let mut frame = FontFrame::starting_at(font_bytes, range.start)?;
        let major_version = frame.read_u16()?;

        frame.skip(2)?;
        if major_version != 1 {
            return None;
        }

        frame.skip(4)?;

        let value_count = usize::from(frame.read_u16()?);
        let store_offset = usize::from(frame.read_u16()?);
        let records_offset = frame.position();

        let item_store = ItemVariationStore::read(font_bytes, range.start + store_offset, axis_count)?;
        let records = font_bytes.get(records_offset..records_offset + value_count * MVAR_VALUE_RECORD_SIZE)?;
        let mut records_frame = FontFrame::new(records);
        let typo_metrics = os2.unwrap_or_default();
        let mut line_metric_records = Vec::new();

        for _ in 0..value_count {
            let tag = records_frame.frame_u32();
            let outer_index = u32::from(records_frame.frame_u16());
            let inner_index = u32::from(records_frame.frame_u16());
            let has_no_variation = outer_index == 0xFFFF && inner_index == 0xFFFF;
            if !has_no_variation
                && (outer_index >= item_store.data_count() || inner_index >= item_store.item_count(outer_index))
            {
                return None;
            }

            let (target, unmodified) = match tag {
                MVAR_TAG_HORIZONTAL_ASCENDER => (LineMetricTarget::Ascender, typo_metrics.typo_ascender),
                MVAR_TAG_HORIZONTAL_DESCENDER => (LineMetricTarget::Descender, typo_metrics.typo_descender),
                MVAR_TAG_HORIZONTAL_LINE_GAP => (LineMetricTarget::LineGap, typo_metrics.typo_line_gap),
                _ => continue,
            };

            line_metric_records.push(LineMetricRecord { target, outer_index, inner_index, unmodified });
        }

        Some(Self { item_store, line_metric_records })
    }

    pub fn apply(
        &self,
        font_bytes: &[u8],
        normalized_coordinates: &[SixteenDotSixteen],
        face_metrics: &mut FaceMetricsUnits,
        os2: &mut Option<Os2Metrics>,
    ) {
        let mut ascender_delta: i16 = 0;
        let mut descender_delta: i16 = 0;
        let mut line_gap_delta: i16 = 0;

        for record in &self.line_metric_records {
            let delta =
                self.item_store.item_delta(font_bytes, normalized_coordinates, record.outer_index, record.inner_index);
            if delta == 0 {
                continue;
            }

            let modified = (i32::from(record.unmodified) + i32::from(delta as i16)) as i16;

            match record.target {
                LineMetricTarget::Ascender => {
                    if let Some(os2) = os2.as_mut() {
                        os2.typo_ascender = modified;
                    }

                    ascender_delta = delta as i16;
                }
                LineMetricTarget::Descender => {
                    if let Some(os2) = os2.as_mut() {
                        os2.typo_descender = modified;
                    }

                    descender_delta = delta as i16;
                }
                LineMetricTarget::LineGap => {
                    if let Some(os2) = os2.as_mut() {
                        os2.typo_line_gap = modified;
                    }

                    line_gap_delta = delta as i16;
                }
            }
        }

        let current_line_gap = (i32::from(face_metrics.height) - i32::from(face_metrics.ascender)
            + i32::from(face_metrics.descender)) as i16;

        face_metrics.ascender = (i32::from(face_metrics.ascender) + i32::from(ascender_delta)) as i16;
        face_metrics.descender = (i32::from(face_metrics.descender) + i32::from(descender_delta)) as i16;
        face_metrics.height = (i32::from(face_metrics.ascender) - i32::from(face_metrics.descender)
            + i32::from(current_line_gap)
            + i32::from(line_gap_delta)) as i16;
    }
}
