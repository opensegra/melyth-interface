use crate::glyph_raster::glyph_outline::OutlineVector;

use super::font_frame::FontFrame;

const ON_CURVE_POINT: u8 = 0x01;
const X_SHORT_VECTOR: u8 = 0x02;
const Y_SHORT_VECTOR: u8 = 0x04;
const REPEAT_FLAG: u8 = 0x08;
const X_POSITIVE_OR_SAME: u8 = 0x10;
const Y_POSITIVE_OR_SAME: u8 = 0x20;
const OVERLAP_SIMPLE: u8 = 0x40;
const MAXIMUM_CONTOUR_COUNT: usize = 0xFFF;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimpleGlyphDefect {
    InvalidOutline,
    TooManyInstructions,
}

impl SimpleGlyphDefect {
    pub fn reason(self) -> &'static str {
        match self {
            Self::InvalidOutline => "its simple outline is malformed",
            Self::TooManyInstructions => "its instruction count runs past the glyph data",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SimpleGlyph {
    pub points: Vec<OutlineVector>,
    pub tags: Vec<u8>,
    pub contour_ends: Vec<u16>,
    pub has_overlap_flag: bool,
}

pub fn read_simple_glyph(body: &[u8], contour_count: usize) -> Result<SimpleGlyph, SimpleGlyphDefect> {
    if contour_count >= MAXIMUM_CONTOUR_COUNT || 2 * contour_count + 2 > body.len() {
        return Err(SimpleGlyphDefect::InvalidOutline);
    }

    let mut frame = FontFrame::new(body);
    let mut contour_ends = Vec::with_capacity(contour_count);
    let mut last_end: i32 = -1;

    for _ in 0..contour_count {
        let contour_end = frame.frame_u16();
        if i32::from(contour_end) <= last_end {
            return Err(SimpleGlyphDefect::InvalidOutline);
        }

        last_end = i32::from(contour_end);
        contour_ends.push(contour_end);
    }

    let point_count = (last_end + 1) as usize;

    let instruction_count = usize::from(frame.frame_u16());
    if instruction_count > frame.bytes_left() {
        return Err(SimpleGlyphDefect::TooManyInstructions);
    }

    frame.skip(instruction_count).ok_or(SimpleGlyphDefect::TooManyInstructions)?;

    let flags = read_point_flags(&mut frame, point_count)?;
    let has_overlap_flag = flags.first().is_some_and(|&flag| flag & OVERLAP_SIMPLE != 0);
    let xs = read_coordinates(&mut frame, &flags, X_SHORT_VECTOR, X_POSITIVE_OR_SAME)?;
    let ys = read_coordinates(&mut frame, &flags, Y_SHORT_VECTOR, Y_POSITIVE_OR_SAME)?;

    Ok(SimpleGlyph {
        points: xs.into_iter().zip(ys).map(|(x, y)| OutlineVector { x, y }).collect(),
        tags: flags.iter().map(|&flag| flag & ON_CURVE_POINT).collect(),
        contour_ends,
        has_overlap_flag,
    })
}

fn read_point_flags(frame: &mut FontFrame<'_>, point_count: usize) -> Result<Vec<u8>, SimpleGlyphDefect> {
    let mut flags = Vec::with_capacity(point_count);

    while flags.len() < point_count {
        let flag = frame.read_u8().ok_or(SimpleGlyphDefect::InvalidOutline)?;

        flags.push(flag);

        if flag & REPEAT_FLAG != 0 {
            let repeat_count = usize::from(frame.read_u8().ok_or(SimpleGlyphDefect::InvalidOutline)?);
            if flags.len() + repeat_count > point_count {
                return Err(SimpleGlyphDefect::InvalidOutline);
            }

            flags.resize(flags.len() + repeat_count, flag);
        }
    }

    Ok(flags)
}

fn read_coordinates(
    frame: &mut FontFrame<'_>,
    flags: &[u8],
    short_vector: u8,
    positive_or_same: u8,
) -> Result<Vec<i64>, SimpleGlyphDefect> {
    let mut coordinate: i64 = 0;
    let mut coordinates = Vec::with_capacity(flags.len());

    for &flag in flags {
        let delta = if flag & short_vector != 0 {
            let magnitude = i64::from(frame.read_u8().ok_or(SimpleGlyphDefect::InvalidOutline)?);
            if flag & positive_or_same != 0 { magnitude } else { -magnitude }
        } else if flag & positive_or_same == 0 {
            i64::from(frame.read_i16().ok_or(SimpleGlyphDefect::InvalidOutline)?)
        } else {
            0
        };

        coordinate += delta;
        coordinates.push(coordinate);
    }

    Ok(coordinates)
}
