use std::ops::Range;

use crate::glyph_raster::glyph_raster_error::GlyphRasterError;
use crate::glyph_raster::unscaled_glyph_source::FaceMetricsUnits;

use super::font_frame::FontFrame;
use super::sfnt_table_directory::{
    SfntTableDirectory, TAG_HEAD, TAG_HHEA, TAG_HMTX, TAG_MAXP, TAG_OS2, TAG_POST, TAG_VHEA, TAG_VMTX,
};

const HEAD_TABLE_SIZE: usize = 54;
const METRICS_HEADER_TABLE_SIZE: usize = 36;
const MAXP_GLYPH_COUNT_SIZE: usize = 6;
const POST_TABLE_SIZE: usize = 32;
const OS2_USE_TYPO_METRICS: u16 = 128;

#[derive(Clone, Copy, Debug, Default)]
pub struct MetricsHeader {
    pub ascender: i16,
    pub descender: i16,
    pub line_gap: i16,
    pub advance_max: u16,
    pub long_metrics_count: u16,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Os2Metrics {
    pub typo_ascender: i16,
    pub typo_descender: i16,
    pub typo_line_gap: i16,
    pub win_ascent: u16,
    pub win_descent: u16,
    pub fs_selection: u16,
}

#[derive(Clone, Debug)]
pub struct MetricsTable {
    pub header: MetricsHeader,
    pub entries: Range<usize>,
}

#[derive(Clone, Debug)]
pub struct SfntHeader {
    pub units_per_em: u16,
    pub index_to_location_format: i16,
    pub maxp_glyph_count: u16,
    pub horizontal: MetricsTable,
    pub vertical: Option<MetricsTable>,
    pub os2: Option<Os2Metrics>,
    pub is_fixed_pitch: bool,
}

impl SfntHeader {
    pub fn read(font_bytes: &[u8], directory: &SfntTableDirectory) -> Result<Self, GlyphRasterError> {
        let head = read_head(font_bytes, directory)?;
        let horizontal_header =
            directory.find(TAG_HHEA).and_then(|range| read_metrics_header(font_bytes, range)).ok_or(
                GlyphRasterError::MalformedTable { table: "hhea", reason: "it is missing or shorter than 36 bytes" },
            )?;
        let horizontal_entries = directory
            .find(TAG_HMTX)
            .ok_or(GlyphRasterError::MalformedTable { table: "hmtx", reason: "it is missing" })?;
        let vertical = directory
            .find(TAG_VHEA)
            .and_then(|range| read_metrics_header(font_bytes, range))
            .and_then(|header| directory.find(TAG_VMTX).map(|entries| MetricsTable { header, entries }));

        Ok(Self {
            units_per_em: head.units_per_em,
            index_to_location_format: head.index_to_location_format,
            maxp_glyph_count: read_maxp_glyph_count(font_bytes, directory),
            horizontal: MetricsTable { header: horizontal_header, entries: horizontal_entries },
            vertical,
            os2: directory.find(TAG_OS2).and_then(|range| read_os2(font_bytes, range)),
            is_fixed_pitch: read_post_fixed_pitch(font_bytes, directory),
        })
    }

    pub fn face_metrics(&self) -> FaceMetricsUnits {
        let horizontal = self.horizontal.header;
        let mut ascender = horizontal.ascender;
        let mut descender = horizontal.descender;
        let mut height = (i32::from(ascender) - i32::from(descender) + i32::from(horizontal.line_gap)) as i16;

        if let Some(os2) = self.os2.filter(|os2| os2.fs_selection & OS2_USE_TYPO_METRICS != 0) {
            ascender = os2.typo_ascender;
            descender = os2.typo_descender;
            height = (i32::from(ascender) - i32::from(descender) + i32::from(os2.typo_line_gap)) as i16;
        } else if ascender == 0
            && descender == 0
            && let Some(os2) = self.os2
        {
            if os2.typo_ascender != 0 || os2.typo_descender != 0 {
                ascender = os2.typo_ascender;
                descender = os2.typo_descender;
                height = (i32::from(ascender) - i32::from(descender) + i32::from(os2.typo_line_gap)) as i16;
            } else {
                ascender = os2.win_ascent as i16;
                descender = (os2.win_descent as i16).wrapping_neg();
                height = (i32::from(ascender) - i32::from(descender)) as i16;
            }
        }

        FaceMetricsUnits {
            units_per_em: self.units_per_em,
            ascender,
            descender,
            height,
            max_advance_width: horizontal.advance_max as i16,
            is_fixed_width: self.is_fixed_pitch,
        }
    }
}

struct HeadFields {
    units_per_em: u16,
    index_to_location_format: i16,
}

fn table_frame(font_bytes: &[u8], range: Range<usize>, minimum_size: usize) -> Option<FontFrame<'_>> {
    let table = font_bytes.get(range)?;
    if table.len() < minimum_size {
        return None;
    }

    Some(FontFrame::new(table))
}

fn read_head(font_bytes: &[u8], directory: &SfntTableDirectory) -> Result<HeadFields, GlyphRasterError> {
    let head = directory
        .find(TAG_HEAD)
        .and_then(|range| read_head_fields(font_bytes, range))
        .ok_or(GlyphRasterError::MalformedTable { table: "head", reason: "it is missing or shorter than 54 bytes" })?;

    if !(16..=16384).contains(&head.units_per_em) {
        return Err(GlyphRasterError::MalformedTable { table: "head", reason: "units per em is outside 16 to 16384" });
    }

    Ok(head)
}

fn read_head_fields(font_bytes: &[u8], range: Range<usize>) -> Option<HeadFields> {
    let mut frame = table_frame(font_bytes, range, HEAD_TABLE_SIZE)?;

    frame.seek(18)?;

    let units_per_em = frame.frame_u16();

    frame.seek(50)?;

    let index_to_location_format = frame.frame_i16();

    Some(HeadFields { units_per_em, index_to_location_format })
}

fn read_metrics_header(font_bytes: &[u8], range: Range<usize>) -> Option<MetricsHeader> {
    let mut frame = table_frame(font_bytes, range, METRICS_HEADER_TABLE_SIZE)?;

    frame.seek(4)?;

    let ascender = frame.frame_i16();
    let descender = frame.frame_i16();
    let line_gap = frame.frame_i16();
    let advance_max = frame.frame_u16();

    frame.seek(34)?;

    let long_metrics_count = frame.frame_u16();

    Some(MetricsHeader { ascender, descender, line_gap, advance_max, long_metrics_count })
}

fn read_maxp_glyph_count(font_bytes: &[u8], directory: &SfntTableDirectory) -> u16 {
    let Some(mut frame) =
        directory.find(TAG_MAXP).and_then(|range| table_frame(font_bytes, range, MAXP_GLYPH_COUNT_SIZE))
    else {
        return 0;
    };

    frame.seek_clamped(4);

    frame.frame_u16()
}

fn read_os2(font_bytes: &[u8], range: Range<usize>) -> Option<Os2Metrics> {
    let table = font_bytes.get(range)?;
    let mut frame = FontFrame::new(table);
    let version = frame.read_u16()?;
    let required_size = match version {
        0 => 78,
        1 => 86,
        2..=4 => 96,
        _ => 100,
    };
    if table.len() < required_size {
        return None;
    }

    frame.seek(62)?;

    let fs_selection = frame.frame_u16();

    frame.seek(68)?;

    let typo_ascender = frame.frame_i16();
    let typo_descender = frame.frame_i16();
    let typo_line_gap = frame.frame_i16();
    let win_ascent = frame.frame_u16();
    let win_descent = frame.frame_u16();

    Some(Os2Metrics { typo_ascender, typo_descender, typo_line_gap, win_ascent, win_descent, fs_selection })
}

fn read_post_fixed_pitch(font_bytes: &[u8], directory: &SfntTableDirectory) -> bool {
    let Some(mut frame) = directory.find(TAG_POST).and_then(|range| table_frame(font_bytes, range, POST_TABLE_SIZE))
    else {
        return false;
    };

    frame.seek_clamped(12);

    frame.frame_u32() != 0
}
