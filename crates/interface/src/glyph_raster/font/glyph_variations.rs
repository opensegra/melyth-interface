use crate::glyph_raster::fixed_arithmetic::{SixteenDotSixteen, fixed_from_f2dot14, fixed_from_int, multiply_fixed};
use crate::glyph_raster::glyph_outline::OutlineVector;
use crate::glyph_raster::glyph_raster_error::GlyphRasterError;

use super::font_frame::FontFrame;
use super::glyph_delta_interpolation::interpolate_missing_deltas;
use super::sfnt_table_directory::{SfntTableDirectory, TAG_GVAR};
use super::tuple_variation_data::{
    PackedPointNumbers, apply_tuple_scalar, fixed_to_integer_rounded, fixed_to_twenty_six_dot_six, read_packed_deltas,
    read_packed_point_numbers,
};

const GVAR_HEADER_SIZE: usize = 20;
const TUPLES_SHARE_POINT_NUMBERS: u16 = 0x8000;
const TUPLE_COUNT_MASK: u16 = 0x0FFF;
const EMBEDDED_PEAK_TUPLE: u16 = 0x8000;
const INTERMEDIATE_REGION: u16 = 0x4000;
const PRIVATE_POINT_NUMBERS: u16 = 0x2000;
const TUPLE_INDEX_MASK: u16 = 0x0FFF;

#[derive(Clone, Copy, Debug, Default)]
pub struct PhantomPointsUnrounded {
    pub horizontal_origin_26_6: OutlineVector,
    pub horizontal_advance_26_6: OutlineVector,
    pub vertical_origin_26_6: OutlineVector,
    pub vertical_advance_26_6: OutlineVector,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PhantomDeltaSuppression {
    pub horizontal: bool,
    pub vertical: bool,
}

#[derive(Clone, Debug, Default)]
pub struct GlyphVariationTable {
    shared_tuples: Vec<SixteenDotSixteen>,
    glyph_data_offsets: Vec<usize>,
}

impl GlyphVariationTable {
    pub fn read(
        font_bytes: &[u8],
        directory: &SfntTableDirectory,
        axis_count: usize,
    ) -> Result<Option<Self>, GlyphRasterError> {
        let rejected = |reason| GlyphRasterError::MalformedTable { table: "gvar", reason };
        let Some(range) = directory.find(TAG_GVAR) else {
            return Ok(None);
        };

        let table_length = range.len();
        let gvar_start = range.start;
        let mut header = FontFrame::starting_at(font_bytes, gvar_start)
            .filter(|frame| frame.bytes_left() >= GVAR_HEADER_SIZE)
            .ok_or(rejected("its header is truncated"))?;
        let version = header.frame_u32();
        let table_axis_count = usize::from(header.frame_u16());
        let shared_tuple_count = usize::from(header.frame_u16());
        let shared_tuples_offset = header.frame_u32() as usize;
        let glyph_count = usize::from(header.frame_u16());
        let flags = header.frame_u16();
        let data_offset = header.frame_u32() as usize;
        if version != 0x0001_0000 {
            return Err(rejected("its version is not 1.0"));
        }
        if table_axis_count != axis_count {
            return Err(rejected("its axis count differs from the fvar table's"));
        }
        if shared_tuple_count * table_axis_count > table_length / 2 {
            return Err(rejected("it claims more shared tuples than it holds"));
        }

        let long_offsets = flags & 1 != 0;
        let offsets_length = (glyph_count + 1) * if long_offsets { 4 } else { 2 };
        if offsets_length > table_length {
            return Err(rejected("it claims more glyphs than it holds"));
        }

        let offsets_start = gvar_start + GVAR_HEADER_SIZE;
        let offsets = font_bytes
            .get(offsets_start..offsets_start + offsets_length)
            .ok_or(rejected("its glyph offsets run past the end of the font"))?;
        let mut offsets_frame = FontFrame::new(offsets);
        let limit = gvar_start + table_length;
        let first_data = gvar_start + data_offset;
        let mut maximum_offset = 0;
        let mut glyph_data_offsets = Vec::with_capacity(glyph_count + 1);

        for _ in 0..=glyph_count {
            let relative = if long_offsets {
                offsets_frame.frame_u32() as usize
            } else {
                usize::from(offsets_frame.frame_u16()) * 2
            };
            let mut offset = first_data + relative;

            if maximum_offset <= offset {
                maximum_offset = offset;
            } else {
                offset = maximum_offset;
            }

            glyph_data_offsets.push(offset.min(limit));
        }

        let mut shared_tuples = Vec::new();

        if shared_tuple_count != 0 {
            let tuples_start = gvar_start + shared_tuples_offset;
            let tuples_length = shared_tuple_count * table_axis_count * 2;
            let tuples = font_bytes
                .get(tuples_start..tuples_start + tuples_length)
                .ok_or(rejected("its shared tuples run past the end of the font"))?;
            let mut tuples_frame = FontFrame::new(tuples);

            shared_tuples = (0..shared_tuple_count * table_axis_count)
                .map(|_| fixed_from_f2dot14(tuples_frame.frame_i16()))
                .collect();
        }

        Ok(Some(Self { shared_tuples, glyph_data_offsets }))
    }

    pub fn apply_glyph_deltas(
        &self,
        font_bytes: &[u8],
        normalized_coordinates: &[SixteenDotSixteen],
        glyph_index: u32,
        points: &mut [OutlineVector],
        contour_ends: &[u16],
        suppression: PhantomDeltaSuppression,
    ) -> Result<Option<PhantomPointsUnrounded>, GlyphRasterError> {
        let malformed = |reason| GlyphRasterError::GlyphMalformed { glyph_index, reason };
        let glyph = glyph_index as usize;
        let glyph_count = self.glyph_data_offsets.len().saturating_sub(1);
        if glyph >= glyph_count || self.glyph_data_offsets[glyph] == self.glyph_data_offsets[glyph + 1] {
            return Ok(None);
        }

        let data_start = self.glyph_data_offsets[glyph];
        let data_size = self.glyph_data_offsets[glyph + 1] - data_start;
        let glyph_data = font_bytes
            .get(data_start..data_start + data_size)
            .ok_or(malformed("its variation data runs past the end of the font"))?;
        let mut frame = FontFrame::new(glyph_data);
        let tuple_count = frame.frame_u16();
        let mut tuple_data_offset = usize::from(frame.frame_u16());
        if tuple_data_offset > data_size || usize::from(tuple_count & TUPLE_COUNT_MASK) * 4 > data_size {
            return Err(malformed("its variation data header is invalid"));
        }

        let mut shared_points = None;

        if tuple_count & TUPLES_SHARE_POINT_NUMBERS != 0 {
            let header_position = frame.position();

            frame.seek_clamped(tuple_data_offset);
            shared_points = read_packed_point_numbers(&mut frame);
            tuple_data_offset = frame.position();
            frame.seek_clamped(header_position);
        }

        let point_count = points.len();
        let axis_count = normalized_coordinates.len();
        let original_points: Vec<OutlineVector> = points
            .iter()
            .map(|point| OutlineVector { x: fixed_from_int(point.x), y: fixed_from_int(point.y) })
            .collect();
        let mut accumulated = vec![OutlineVector::default(); point_count];
        let mut peak: Vec<SixteenDotSixteen> = vec![0; axis_count];
        let mut intermediate_start = vec![0; axis_count];
        let mut intermediate_end = vec![0; axis_count];

        for _ in 0..(tuple_count & TUPLE_COUNT_MASK) {
            let tuple_data_size = usize::from(frame.frame_u16());
            let tuple_index = frame.frame_u16();
            let tuple_peak: &[SixteenDotSixteen] = if tuple_index & EMBEDDED_PEAK_TUPLE != 0 {
                for coordinate in peak.iter_mut() {
                    *coordinate = fixed_from_f2dot14(frame.frame_i16());
                }

                peak.as_slice()
            } else {
                let shared_start = usize::from(tuple_index & TUPLE_INDEX_MASK) * axis_count;
                self.shared_tuples
                    .get(shared_start..shared_start + axis_count)
                    .ok_or(malformed("a tuple names a shared tuple that does not exist"))?
            };

            if tuple_index & INTERMEDIATE_REGION != 0 {
                for coordinate in intermediate_start.iter_mut() {
                    *coordinate = fixed_from_f2dot14(frame.frame_i16());
                }

                for coordinate in intermediate_end.iter_mut() {
                    *coordinate = fixed_from_f2dot14(frame.frame_i16());
                }
            }

            let scalar = apply_tuple_scalar(
                normalized_coordinates,
                tuple_index & INTERMEDIATE_REGION != 0,
                tuple_peak,
                &intermediate_start,
                &intermediate_end,
            );
            if scalar == 0 {
                tuple_data_offset += tuple_data_size;
                continue;
            }

            let header_position = frame.position();

            frame.seek_clamped(tuple_data_offset);

            let private_points;
            let tuple_points = if tuple_index & PRIVATE_POINT_NUMBERS != 0 {
                private_points = read_packed_point_numbers(&mut frame);
                private_points.as_ref()
            } else {
                shared_points.as_ref()
            };
            let delta_count = match tuple_points {
                Some(PackedPointNumbers::Listed(numbers)) => numbers.len(),
                _ => point_count,
            };
            let deltas_x = read_packed_deltas(&mut frame, delta_count);
            let deltas_y = read_packed_deltas(&mut frame, delta_count);

            if let (Some(tuple_points), Some(deltas_x), Some(deltas_y)) = (tuple_points, deltas_x, deltas_y) {
                accumulate_tuple_deltas(
                    tuple_points,
                    &deltas_x,
                    &deltas_y,
                    scalar,
                    &original_points,
                    contour_ends,
                    &mut accumulated,
                );
            }

            tuple_data_offset += tuple_data_size;
            frame.seek_clamped(header_position);
        }

        let phantom_start = point_count - 4;

        if suppression.horizontal {
            accumulated[phantom_start] = OutlineVector::default();
            accumulated[phantom_start + 1] = OutlineVector::default();
        }
        if suppression.vertical {
            accumulated[phantom_start + 2] = OutlineVector::default();
            accumulated[phantom_start + 3] = OutlineVector::default();
        }

        let mut unrounded_phantoms = [OutlineVector::default(); 4];

        for (index, (point, delta)) in points.iter_mut().zip(&accumulated).enumerate() {
            if index >= phantom_start {
                unrounded_phantoms[index - phantom_start] = OutlineVector {
                    x: point.x * 64 + fixed_to_twenty_six_dot_six(delta.x),
                    y: point.y * 64 + fixed_to_twenty_six_dot_six(delta.y),
                };
            }

            point.x += fixed_to_integer_rounded(delta.x);
            point.y += fixed_to_integer_rounded(delta.y);
        }

        Ok(Some(PhantomPointsUnrounded {
            horizontal_origin_26_6: unrounded_phantoms[0],
            horizontal_advance_26_6: unrounded_phantoms[1],
            vertical_origin_26_6: unrounded_phantoms[2],
            vertical_advance_26_6: unrounded_phantoms[3],
        }))
    }
}

fn accumulate_tuple_deltas(
    tuple_points: &PackedPointNumbers,
    deltas_x: &[SixteenDotSixteen],
    deltas_y: &[SixteenDotSixteen],
    scalar: SixteenDotSixteen,
    original_points: &[OutlineVector],
    contour_ends: &[u16],
    accumulated: &mut [OutlineVector],
) {
    match tuple_points {
        PackedPointNumbers::All => {
            for ((total, &delta_x), &delta_y) in accumulated.iter_mut().zip(deltas_x).zip(deltas_y) {
                total.x = total.x.wrapping_add(multiply_fixed(delta_x, scalar));
                total.y = total.y.wrapping_add(multiply_fixed(delta_y, scalar));
            }
        }
        PackedPointNumbers::Listed(numbers) => {
            let point_count = original_points.len();
            let mut has_delta = vec![false; point_count];
            let mut moved_points = original_points.to_vec();

            for ((&number, &delta_x), &delta_y) in numbers.iter().zip(deltas_x).zip(deltas_y) {
                let index = usize::from(number);
                if index >= point_count {
                    continue;
                }

                has_delta[index] = true;
                moved_points[index].x = moved_points[index].x.wrapping_add(multiply_fixed(delta_x, scalar));
                moved_points[index].y = moved_points[index].y.wrapping_add(multiply_fixed(delta_y, scalar));
            }

            interpolate_missing_deltas(contour_ends, &mut moved_points, original_points, &has_delta);

            for ((total, moved), original) in accumulated.iter_mut().zip(&moved_points).zip(original_points) {
                total.x = total.x.wrapping_add(moved.x.wrapping_sub(original.x));
                total.y = total.y.wrapping_add(moved.y.wrapping_sub(original.y));
            }
        }
    }
}
