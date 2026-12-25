use std::ops::Range;

use ttf_parser::RawFace;

use crate::glyph_raster::glyph_raster_error::GlyphRasterError;

pub const TAG_AVAR: u32 = u32::from_be_bytes(*b"avar");
pub const TAG_CMAP: u32 = u32::from_be_bytes(*b"cmap");
pub const TAG_FVAR: u32 = u32::from_be_bytes(*b"fvar");
pub const TAG_GLYF: u32 = u32::from_be_bytes(*b"glyf");
pub const TAG_GVAR: u32 = u32::from_be_bytes(*b"gvar");
pub const TAG_HEAD: u32 = u32::from_be_bytes(*b"head");
pub const TAG_HHEA: u32 = u32::from_be_bytes(*b"hhea");
pub const TAG_HMTX: u32 = u32::from_be_bytes(*b"hmtx");
pub const TAG_HVAR: u32 = u32::from_be_bytes(*b"HVAR");
pub const TAG_LOCA: u32 = u32::from_be_bytes(*b"loca");
pub const TAG_MAXP: u32 = u32::from_be_bytes(*b"maxp");
pub const TAG_MVAR: u32 = u32::from_be_bytes(*b"MVAR");
pub const TAG_OS2: u32 = u32::from_be_bytes(*b"OS/2");
pub const TAG_POST: u32 = u32::from_be_bytes(*b"post");
pub const TAG_VHEA: u32 = u32::from_be_bytes(*b"vhea");
pub const TAG_VMTX: u32 = u32::from_be_bytes(*b"vmtx");
pub const TAG_VVAR: u32 = u32::from_be_bytes(*b"VVAR");

const MAGIC_OPEN_TYPE_CFF: [u8; 4] = *b"OTTO";

#[derive(Clone, Copy, Debug)]
struct SfntTableRecord {
    tag: u32,
    offset: usize,
    length: usize,
}

#[derive(Clone, Debug, Default)]
pub struct SfntTableDirectory {
    records: Vec<SfntTableRecord>,
}

impl SfntTableDirectory {
    pub fn read(font_bytes: &[u8]) -> Result<Self, GlyphRasterError> {
        if font_bytes.get(..4) == Some(&MAGIC_OPEN_TYPE_CFF[..]) {
            return Err(GlyphRasterError::FontRejected { reason: "the font has CFF outlines, not TrueType ones" });
        }

        let raw_face = RawFace::parse(font_bytes, 0)
            .map_err(|_| GlyphRasterError::FontRejected { reason: "its table directory is unreadable" })?;
        let font_size = font_bytes.len();
        let mut records = Vec::new();

        for record in raw_face.table_records {
            let offset = record.offset as usize;
            let mut length = record.length as usize;
            if offset > font_size {
                continue;
            }
            if length > font_size - offset {
                if record.tag.0 != TAG_HMTX && record.tag.0 != TAG_VMTX {
                    continue;
                }

                length = (font_size - offset) & !3;
            }

            records.push(SfntTableRecord { tag: record.tag.0, offset, length });
        }

        if records.is_empty() {
            return Err(GlyphRasterError::FontRejected { reason: "it has no valid tables" });
        }

        Ok(Self { records })
    }

    pub fn find(&self, tag: u32) -> Option<Range<usize>> {
        self.records
            .iter()
            .find(|record| record.tag == tag && record.length != 0)
            .map(|record| record.offset..record.offset + record.length)
    }

    pub fn distance_to_next_table(&self, position: usize, font_size: usize) -> usize {
        let following_distance = self
            .records
            .iter()
            .filter(|record| record.offset > position)
            .map(|record| record.offset - position)
            .filter(|&distance| distance < 0x7FFF_FFFF)
            .min();

        following_distance.unwrap_or(font_size.saturating_sub(position))
    }
}
