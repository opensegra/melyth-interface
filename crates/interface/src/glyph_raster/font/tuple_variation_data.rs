use crate::glyph_raster::fixed_arithmetic::{
    FIXED_ONE, SixteenDotSixteen, TwentySixDotSix, fixed_from_int, multiply_divide,
};

use super::font_frame::FontFrame;

const POINTS_ARE_WORDS: u8 = 0x80;
const POINT_RUN_COUNT_MASK: u8 = 0x7F;
const DELTAS_ARE_ZERO: u8 = 0x80;
const DELTAS_ARE_WORDS: u8 = 0x40;
const DELTA_RUN_COUNT_MASK: u8 = 0x3F;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackedPointNumbers {
    All,
    Listed(Vec<u16>),
}

pub fn fixed_to_integer_rounded(fixed: SixteenDotSixteen) -> i64 {
    i64::from((fixed.wrapping_add(0x8000) >> 16) as i16)
}

pub fn fixed_to_twenty_six_dot_six(fixed: SixteenDotSixteen) -> TwentySixDotSix {
    fixed.wrapping_add(0x200) >> 10
}

pub fn read_packed_point_numbers(frame: &mut FontFrame<'_>) -> Option<PackedPointNumbers> {
    let mut point_count = u32::from(frame.frame_u8());
    if point_count == 0 {
        return Some(PackedPointNumbers::All);
    }
    if point_count & u32::from(POINTS_ARE_WORDS) != 0 {
        point_count = ((point_count & u32::from(POINT_RUN_COUNT_MASK)) << 8) | u32::from(frame.frame_u8());
    }
    if point_count == 0 {
        return None;
    }

    let mut run = *frame;
    let mut numbers = Vec::with_capacity(point_count as usize);
    let mut current: u16 = 0;

    while (numbers.len() as u32) < point_count {
        let run_header = run.read_u8()?;
        let remaining = point_count - numbers.len() as u32;
        let run_length = (u32::from(run_header & POINT_RUN_COUNT_MASK) + 1).min(remaining);
        let are_words = run_header & POINTS_ARE_WORDS != 0;
        let run_bytes = if are_words { 2 * run_length } else { run_length };
        if run_bytes as usize > run.bytes_left() {
            return None;
        }

        for _ in 0..run_length {
            let step = if are_words { run.frame_u16() } else { u16::from(run.frame_u8()) };

            current = current.wrapping_add(step);
            numbers.push(current);
        }
    }

    *frame = run;

    Some(PackedPointNumbers::Listed(numbers))
}

pub fn read_packed_deltas(frame: &mut FontFrame<'_>, delta_count: usize) -> Option<Vec<SixteenDotSixteen>> {
    if delta_count == 0 {
        return None;
    }

    let mut run = *frame;
    let mut deltas = Vec::with_capacity(delta_count);

    while deltas.len() < delta_count {
        let run_header = run.read_u8()?;
        let run_length = (usize::from(run_header & DELTA_RUN_COUNT_MASK) + 1).min(delta_count - deltas.len());

        if run_header & DELTAS_ARE_ZERO != 0 {
            deltas.resize(deltas.len() + run_length, 0);
        } else if run_header & DELTAS_ARE_WORDS != 0 {
            if 2 * run_length > run.bytes_left() {
                return None;
            }

            for _ in 0..run_length {
                deltas.push(fixed_from_int(i64::from(run.frame_i16())));
            }
        } else {
            if run_length > run.bytes_left() {
                return None;
            }

            for _ in 0..run_length {
                deltas.push(fixed_from_int(i64::from(run.read_i8().unwrap_or(0))));
            }
        }
    }

    *frame = run;

    Some(deltas)
}

pub fn apply_tuple_scalar(
    normalized_coordinates: &[SixteenDotSixteen],
    is_intermediate: bool,
    peak: &[SixteenDotSixteen],
    intermediate_start: &[SixteenDotSixteen],
    intermediate_end: &[SixteenDotSixteen],
) -> SixteenDotSixteen {
    let mut scalar = FIXED_ONE;

    for (axis, &coordinate) in normalized_coordinates.iter().enumerate() {
        let tuple_coordinate = peak[axis];
        if tuple_coordinate == coordinate || tuple_coordinate == 0 {
            continue;
        }

        if !is_intermediate {
            let fits =
                (tuple_coordinate > coordinate && coordinate > 0) || (tuple_coordinate < coordinate && coordinate < 0);
            if !fits {
                return 0;
            }

            scalar = multiply_divide(scalar, coordinate, tuple_coordinate);
            continue;
        }

        let start = intermediate_start[axis];
        let end = intermediate_end[axis];
        if coordinate <= start || coordinate >= end {
            return 0;
        }

        scalar = if coordinate < tuple_coordinate {
            multiply_divide(scalar, coordinate - start, tuple_coordinate - start)
        } else {
            multiply_divide(scalar, end - coordinate, end - tuple_coordinate)
        };
    }

    scalar
}
