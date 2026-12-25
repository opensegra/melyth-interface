use std::ops::Range;

use crate::glyph_raster::glyph_raster_error::GlyphRasterError;

use super::font_frame::FontFrame;
use super::sfnt_table_directory::{SfntTableDirectory, TAG_GLYF, TAG_LOCA};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlyphDataLocation {
    pub offset: usize,
    pub byte_count: usize,
}

#[derive(Clone, Debug)]
pub struct GlyphLocations {
    glyf: Option<Range<usize>>,
    locations: Range<usize>,
    location_count: usize,
    long_offsets: bool,
}

impl GlyphLocations {
    pub fn read(
        font_bytes: &[u8],
        directory: &SfntTableDirectory,
        index_to_location_format: i16,
        glyph_count: &mut u32,
    ) -> Result<Self, GlyphRasterError> {
        let glyf = directory.find(TAG_GLYF);
        let loca = directory
            .find(TAG_LOCA)
            .ok_or(GlyphRasterError::MalformedTable { table: "loca", reason: "it is missing" })?;
        let long_offsets = index_to_location_format != 0;
        let shift = if long_offsets { 2 } else { 1 };
        let mut table_length = loca.len().min(0x10000 << shift);
        let mut location_count = table_length >> shift;

        let wanted_count = *glyph_count as usize + 1;

        if location_count < wanted_count {
            let wanted_length = wanted_count << shift;
            if wanted_length <= directory.distance_to_next_table(loca.start, font_bytes.len()) {
                location_count = wanted_count;
                table_length = wanted_length;
            } else {
                *glyph_count = location_count.saturating_sub(1) as u32;
            }
        }
        if loca.start + table_length > font_bytes.len() {
            return Err(GlyphRasterError::MalformedTable { table: "loca", reason: "it runs past the end of the font" });
        }

        Ok(Self { glyf, locations: loca.start..loca.start + table_length, location_count, long_offsets })
    }

    pub fn glyf_start(&self) -> Option<usize> {
        self.glyf.as_ref().map(|range| range.start)
    }

    pub fn locate(&self, font_bytes: &[u8], glyph_index: u32) -> GlyphDataLocation {
        let glyf_length = self.glyf.as_ref().map_or(0, Range::len);
        let glyph = glyph_index as usize;
        let (start, mut end) = self.read_offsets(font_bytes, glyph);

        if start > glyf_length {
            return GlyphDataLocation { offset: 0, byte_count: 0 };
        }
        if end > glyf_length {
            if Some(glyph) == self.location_count.checked_sub(2) {
                end = glyf_length;
            } else {
                return GlyphDataLocation { offset: 0, byte_count: 0 };
            }
        }

        let byte_count = if end >= start { end - start } else { glyf_length - start };

        GlyphDataLocation { offset: start, byte_count }
    }

    fn read_offsets(&self, font_bytes: &[u8], glyph: usize) -> (usize, usize) {
        if glyph >= self.location_count {
            return (0, 0);
        }

        let entry_size = if self.long_offsets { 4 } else { 2 };
        let Some(mut frame) = FontFrame::starting_at(font_bytes, self.locations.start + glyph * entry_size) else {
            return (0, 0);
        };

        let has_next = glyph + 2 <= self.location_count;
        let read_offset = |frame: &mut FontFrame<'_>| {
            if self.long_offsets { frame.frame_u32() as usize } else { usize::from(frame.frame_u16()) * 2 }
        };
        let start = read_offset(&mut frame);
        let end = if has_next { read_offset(&mut frame) } else { start };

        (start, end)
    }
}
