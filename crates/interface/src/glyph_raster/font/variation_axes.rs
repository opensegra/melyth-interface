use std::ops::Range;

use crate::glyph_raster::fixed_arithmetic::{
    FIXED_ONE, SixteenDotSixteen, divide_fixed, fixed_from_f2dot14, multiply_divide,
};

use super::font_frame::FontFrame;
use super::item_variation_store::{DeltaSetIndexMap, ItemVariationStore};
use super::sfnt_table_directory::{SfntTableDirectory, TAG_AVAR, TAG_FVAR};

const FVAR_MINIMUM_SIZE: usize = 20;
const FVAR_AXIS_RECORD_SIZE: u16 = 20;
const MAXIMUM_AXIS_COUNT: u16 = 0x3FFE;
const MAXIMUM_INSTANCE_COUNT: u16 = 0x7EFF;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VariationAxis {
    pub tag: [u8; 4],
    pub minimum: SixteenDotSixteen,
    pub default: SixteenDotSixteen,
    pub maximum: SixteenDotSixteen,
}

#[derive(Clone, Copy, Debug, Default)]
struct AxisValueMapping {
    from_coordinate: SixteenDotSixteen,
    to_coordinate: SixteenDotSixteen,
}

#[derive(Clone, Debug, Default)]
pub struct AxisVariationTable {
    segments: Option<Vec<Vec<AxisValueMapping>>>,
    item_store: Option<ItemVariationStore>,
    axis_map: Option<DeltaSetIndexMap>,
}

pub fn read_variation_axes(font_bytes: &[u8], directory: &SfntTableDirectory) -> Option<Vec<VariationAxis>> {
    let range = directory.find(TAG_FVAR)?;
    let fvar_length = range.len();
    let mut frame = FontFrame::starting_at(font_bytes, range.start)?;
    if fvar_length < FVAR_MINIMUM_SIZE {
        return None;
    }

    let version = frame.read_u32()?;
    let data_offset = frame.read_u16()?;

    frame.skip(2)?;

    let axis_count = frame.read_u16()?;
    let axis_size = frame.read_u16()?;
    let instance_count = frame.read_u16()?;
    let instance_size = frame.read_u16()?;
    let data_size = usize::from(data_offset)
        + usize::from(axis_size) * usize::from(axis_count)
        + usize::from(instance_size) * usize::from(instance_count);
    let is_valid = version == 0x0001_0000
        && axis_size == FVAR_AXIS_RECORD_SIZE
        && axis_count != 0
        && axis_count <= MAXIMUM_AXIS_COUNT
        && (u32::from(instance_size) == 4 + 4 * u32::from(axis_count)
            || u32::from(instance_size) == 6 + 4 * u32::from(axis_count))
        && instance_count <= MAXIMUM_INSTANCE_COUNT
        && data_size <= fvar_length;
    if !is_valid {
        return None;
    }

    frame.seek(range.start + usize::from(data_offset))?;

    let mut axes = Vec::with_capacity(usize::from(axis_count));

    for _ in 0..axis_count {
        let tag = frame.read_u32()?.to_be_bytes();
        let mut minimum = SixteenDotSixteen::from(frame.read_i32()?);
        let default = SixteenDotSixteen::from(frame.read_i32()?);
        let mut maximum = SixteenDotSixteen::from(frame.read_i32()?);

        frame.skip(4)?;
        if minimum > default || default > maximum {
            minimum = default;
            maximum = default;
        }

        axes.push(VariationAxis { tag, minimum, default, maximum });
    }

    Some(axes)
}

pub fn read_axis_variation_table(
    font_bytes: &[u8],
    directory: &SfntTableDirectory,
    axis_count: usize,
) -> Option<AxisVariationTable> {
    let range = directory.find(TAG_AVAR)?;
    let table = font_bytes.get(range.clone())?;
    let mut frame = FontFrame::new(table);
    let version = frame.frame_u32();
    let table_axis_count = frame.frame_u32();
    if version != 0x0001_0000 && version != 0x0002_0000 {
        return None;
    }
    if table_axis_count as usize != axis_count {
        return None;
    }

    let mut avar = AxisVariationTable::default();
    let mut segments = Vec::with_capacity(axis_count);

    for _ in 0..axis_count {
        let pair_count = frame.frame_u16();
        if usize::from(pair_count) * 4 > table.len() {
            return Some(avar);
        }

        let mappings: Vec<AxisValueMapping> = (0..pair_count)
            .map(|_| AxisValueMapping {
                from_coordinate: fixed_from_f2dot14(frame.frame_i16()),
                to_coordinate: fixed_from_f2dot14(frame.frame_i16()),
            })
            .collect();

        segments.push(mappings);
    }

    avar.segments = Some(segments);

    if version < 0x0002_0000 {
        return Some(avar);
    }

    read_axis_variation_store(font_bytes, range, frame, axis_count, &mut avar);

    Some(avar)
}

fn read_axis_variation_store(
    font_bytes: &[u8],
    range: Range<usize>,
    mut frame: FontFrame<'_>,
    axis_count: usize,
    avar: &mut AxisVariationTable,
) {
    let axis_map_offset = frame.frame_u32() as usize;
    let store_offset = frame.frame_u32() as usize;

    if store_offset != 0 {
        let Some(store) = ItemVariationStore::read(font_bytes, range.start + store_offset, axis_count) else {
            return;
        };

        avar.item_store = Some(store);
    }

    if axis_map_offset != 0 {
        let empty_store = ItemVariationStore::default();
        let store = avar.item_store.as_ref().unwrap_or(&empty_store);

        avar.axis_map = DeltaSetIndexMap::read(font_bytes, range.start + axis_map_offset, store, range.len());
    }
}

pub fn normalize_design_coordinates(
    font_bytes: &[u8],
    axes: &[VariationAxis],
    avar: Option<&AxisVariationTable>,
    design_coordinates: &[SixteenDotSixteen],
    coordinate_count: usize,
) -> Vec<SixteenDotSixteen> {
    let coordinate_count = coordinate_count.min(axes.len());
    let mut normalized: Vec<SixteenDotSixteen> = axes
        .iter()
        .zip(design_coordinates)
        .take(coordinate_count)
        .map(|(axis, &coordinate)| normalize_axis_coordinate(axis, coordinate))
        .collect();

    normalized.resize(axes.len(), 0);

    if let Some(avar) = avar {
        if let Some(segments) = &avar.segments {
            for (coordinate, mappings) in normalized.iter_mut().zip(segments) {
                *coordinate = map_through_segment(*coordinate, mappings);
            }
        }
        if let Some(store) = &avar.item_store {
            normalized = vary_normalized_coordinates(font_bytes, store, avar.axis_map.as_ref(), &normalized);
        }
    }

    normalized
}

fn normalize_axis_coordinate(axis: &VariationAxis, coordinate: SixteenDotSixteen) -> SixteenDotSixteen {
    if coordinate > axis.default {
        if coordinate >= axis.maximum {
            FIXED_ONE
        } else {
            divide_fixed(coordinate.wrapping_sub(axis.default), axis.maximum.wrapping_sub(axis.default))
        }
    } else if coordinate < axis.default {
        if coordinate <= axis.minimum {
            -FIXED_ONE
        } else {
            divide_fixed(coordinate.wrapping_sub(axis.default), axis.default.wrapping_sub(axis.minimum))
        }
    } else {
        0
    }
}

fn map_through_segment(coordinate: SixteenDotSixteen, mappings: &[AxisValueMapping]) -> SixteenDotSixteen {
    for pair in mappings.windows(2) {
        let (previous, next) = (pair[0], pair[1]);
        if coordinate < next.from_coordinate {
            return multiply_divide(
                coordinate - previous.from_coordinate,
                next.to_coordinate - previous.to_coordinate,
                next.from_coordinate - previous.from_coordinate,
            ) + previous.to_coordinate;
        }
    }

    coordinate
}

fn vary_normalized_coordinates(
    font_bytes: &[u8],
    store: &ItemVariationStore,
    axis_map: Option<&DeltaSetIndexMap>,
    normalized: &[SixteenDotSixteen],
) -> Vec<SixteenDotSixteen> {
    normalized
        .iter()
        .enumerate()
        .map(|(axis_index, &coordinate)| {
            let axis_index = axis_index as u32;
            let (outer_index, inner_index) =
                axis_map.and_then(|map| map.indices_for(axis_index)).unwrap_or((0, axis_index));
            let delta = store.item_delta(font_bytes, normalized, outer_index, inner_index);
            let varied = coordinate + SixteenDotSixteen::from(delta.wrapping_mul(4));

            varied.clamp(-FIXED_ONE, FIXED_ONE)
        })
        .collect()
}
