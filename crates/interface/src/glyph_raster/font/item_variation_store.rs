use crate::glyph_raster::fixed_arithmetic::{FIXED_ONE, SixteenDotSixteen, fixed_from_f2dot14, multiply_divide};

use super::font_frame::FontFrame;

const NO_VARIATION_INDEX: u32 = 0xFFFF;
const MAXIMUM_REGION_COUNT: u16 = 32768;

#[derive(Clone, Copy, Debug, Default)]
struct RegionAxisCoordinates {
    start: SixteenDotSixteen,
    peak: SixteenDotSixteen,
    end: SixteenDotSixteen,
}

#[derive(Clone, Debug, Default)]
struct ItemVariationData {
    item_count: u32,
    word_delta_count: usize,
    long_words: bool,
    region_indices: Vec<u16>,
    delta_set_offset: usize,
}

impl ItemVariationData {
    fn bytes_per_item(&self) -> usize {
        let byte_count = self.word_delta_count + self.region_indices.len();

        if self.long_words { byte_count * 2 } else { byte_count }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ItemVariationStore {
    regions: Vec<Vec<RegionAxisCoordinates>>,
    variation_data: Vec<ItemVariationData>,
}

impl ItemVariationStore {
    pub fn read(font_bytes: &[u8], offset: usize, axis_count: usize) -> Option<Self> {
        let mut frame = FontFrame::starting_at(font_bytes, offset)?;
        if frame.read_u16()? != 1 {
            return None;
        }

        let region_list_offset = frame.read_u32()? as usize;
        let data_count = frame.read_u16()?;
        if data_count == 0 {
            return None;
        }

        let mut data_offsets = Vec::with_capacity(usize::from(data_count));

        for _ in 0..data_count {
            data_offsets.push(frame.read_u32()? as usize);
        }

        frame.seek(offset.checked_add(region_list_offset)?)?;
        if usize::from(frame.read_u16()?) != axis_count {
            return None;
        }

        let region_count = frame.read_u16()?;
        if region_count >= MAXIMUM_REGION_COUNT {
            return None;
        }

        let mut regions = Vec::with_capacity(usize::from(region_count));

        for _ in 0..region_count {
            let mut axes = Vec::with_capacity(axis_count);

            for _ in 0..axis_count {
                let start = frame.read_i16()?;
                let mut peak = frame.read_i16()?;
                let end = frame.read_i16()?;

                if (start < 0 && end > 0) || start > peak || peak > end {
                    peak = 0;
                }

                axes.push(RegionAxisCoordinates {
                    start: fixed_from_f2dot14(start),
                    peak: fixed_from_f2dot14(peak),
                    end: fixed_from_f2dot14(end),
                });
            }

            regions.push(axes);
        }

        let mut variation_data = Vec::with_capacity(data_offsets.len());

        for data_offset in data_offsets {
            frame.seek(offset.checked_add(data_offset)?)?;

            let item_count = frame.read_u16()?;
            let word_delta_field = frame.read_u16()?;
            let region_index_count = frame.read_u16()?;
            let long_words = word_delta_field & 0x8000 != 0;
            let word_delta_count = word_delta_field & 0x7FFF;
            if word_delta_count > region_index_count || region_index_count > region_count {
                return None;
            }

            let mut region_indices = Vec::with_capacity(usize::from(region_index_count));

            for _ in 0..region_index_count {
                let region_index = frame.read_u16()?;
                if region_index >= region_count {
                    return None;
                }

                region_indices.push(region_index);
            }

            let variation_data_entry = ItemVariationData {
                item_count: u32::from(item_count),
                word_delta_count: usize::from(word_delta_count),
                long_words,
                region_indices,
                delta_set_offset: frame.position(),
            };

            frame.skip(variation_data_entry.bytes_per_item() * usize::from(item_count))?;
            variation_data.push(variation_data_entry);
        }

        Some(Self { regions, variation_data })
    }

    pub fn data_count(&self) -> u32 {
        self.variation_data.len() as u32
    }

    pub fn item_count(&self, outer_index: u32) -> u32 {
        self.variation_data.get(outer_index as usize).map_or(0, |variation_data_entry| variation_data_entry.item_count)
    }

    pub fn item_delta(
        &self,
        font_bytes: &[u8],
        normalized_coordinates: &[SixteenDotSixteen],
        outer_index: u32,
        inner_index: u32,
    ) -> i32 {
        if outer_index == NO_VARIATION_INDEX && inner_index == NO_VARIATION_INDEX {
            return 0;
        }
        let Some(variation_data_entry) = self.variation_data.get(outer_index as usize) else {
            return 0;
        };
        if inner_index >= variation_data_entry.item_count || variation_data_entry.region_indices.is_empty() {
            return 0;
        }

        let item_start =
            variation_data_entry.delta_set_offset + variation_data_entry.bytes_per_item() * inner_index as usize;
        let Some(mut frame) = FontFrame::starting_at(font_bytes, item_start) else {
            return 0;
        };

        let mut weighted_sum: i64 = 0;

        for (master, &region_index) in variation_data_entry.region_indices.iter().enumerate() {
            let is_word = master < variation_data_entry.word_delta_count;
            let delta = match (variation_data_entry.long_words, is_word) {
                (true, true) => frame.frame_i32(),
                (true, false) => i32::from(frame.frame_i16()),
                (false, true) => i32::from(frame.frame_i16()),
                (false, false) => i32::from(frame.read_i8().unwrap_or(0)),
            };
            let scalar = self.region_scalar(usize::from(region_index), normalized_coordinates);

            weighted_sum = weighted_sum.wrapping_add(scalar.wrapping_mul(i64::from(delta)));
        }

        (weighted_sum.wrapping_add(0x8000) >> 16) as i32
    }

    fn region_scalar(&self, region_index: usize, normalized_coordinates: &[SixteenDotSixteen]) -> SixteenDotSixteen {
        let Some(axes) = self.regions.get(region_index) else {
            return 0;
        };

        let mut scalar = FIXED_ONE;

        for (axis, &coordinate) in axes.iter().zip(normalized_coordinates) {
            if axis.peak == coordinate || axis.peak == 0 {
                continue;
            }
            if coordinate <= axis.start || coordinate >= axis.end {
                return 0;
            }

            scalar = if coordinate < axis.peak {
                multiply_divide(scalar, coordinate - axis.start, axis.peak - axis.start)
            } else {
                multiply_divide(scalar, axis.end - coordinate, axis.end - axis.peak)
            };
        }

        scalar
    }
}

#[derive(Clone, Debug, Default)]
pub struct DeltaSetIndexMap {
    outer_indices: Vec<u32>,
    inner_indices: Vec<u32>,
}

impl DeltaSetIndexMap {
    pub fn read(font_bytes: &[u8], offset: usize, store: &ItemVariationStore, table_length: usize) -> Option<Self> {
        let mut frame = FontFrame::starting_at(font_bytes, offset)?;
        let format = frame.read_u8()?;
        let entry_format = frame.read_u8()?;
        let map_count = match format {
            0 => u32::from(frame.read_u16()?),
            1 => frame.read_u32()?,
            _ => return None,
        };
        if entry_format & 0xC0 != 0 {
            return None;
        }

        let entry_size = u32::from((entry_format & 0x30) >> 4) + 1;
        let inner_bit_count = u32::from(entry_format & 0x0F) + 1;
        let inner_index_mask = (1_u32 << inner_bit_count) - 1;
        if u64::from(map_count) * u64::from(entry_size) > table_length as u64 {
            return None;
        }

        let mut outer_indices = Vec::with_capacity(map_count as usize);
        let mut inner_indices = Vec::with_capacity(map_count as usize);

        for _ in 0..map_count {
            let mut map_entry: u32 = 0;

            for _ in 0..entry_size {
                map_entry = (map_entry << 8) | u32::from(frame.read_u8()?);
            }

            if map_entry == 0xFFFF_FFFF {
                outer_indices.push(NO_VARIATION_INDEX);
                inner_indices.push(NO_VARIATION_INDEX);
                continue;
            }

            let outer_index = map_entry >> inner_bit_count;
            if outer_index >= store.data_count() {
                return None;
            }

            let inner_index = map_entry & inner_index_mask;
            if inner_index >= store.item_count(outer_index) {
                return None;
            }

            outer_indices.push(outer_index);
            inner_indices.push(inner_index);
        }

        Some(Self { outer_indices, inner_indices })
    }

    pub fn indices_for(&self, delta_set_index: u32) -> Option<(u32, u32)> {
        let last = self.outer_indices.len().checked_sub(1)?;
        let entry = (delta_set_index as usize).min(last);

        Some((self.outer_indices[entry], self.inner_indices[entry]))
    }
}
