use super::font_frame::FontFrame;
use super::sfnt_header::MetricsTable;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SideBearingAndAdvance {
    pub bearing: i16,
    pub advance: u16,
}

pub fn read_side_metrics(font_bytes: &[u8], table: &MetricsTable, glyph_index: u32) -> SideBearingAndAdvance {
    let long_metrics_count = u32::from(table.header.long_metrics_count);
    let table_end = table.entries.end;
    let mut frame = FontFrame::new(font_bytes);

    if long_metrics_count == 0 {
        return SideBearingAndAdvance::default();
    }

    if glyph_index < long_metrics_count {
        let position = table.entries.start + 4 * glyph_index as usize;
        if position + 4 > table_end || frame.seek(position).is_none() {
            return SideBearingAndAdvance::default();
        }
        let (Some(advance), Some(bearing)) = (frame.read_u16(), frame.read_i16()) else {
            return SideBearingAndAdvance::default();
        };

        return SideBearingAndAdvance { bearing, advance };
    }

    let advance_position = table.entries.start + 4 * (long_metrics_count as usize - 1);
    if advance_position + 2 > table_end || frame.seek(advance_position).is_none() {
        return SideBearingAndAdvance::default();
    }
    let Some(advance) = frame.read_u16() else {
        return SideBearingAndAdvance::default();
    };

    let bearing_position = advance_position + 4 + 2 * (glyph_index - long_metrics_count) as usize;
    let bearing = if bearing_position + 2 > table_end || frame.seek(bearing_position).is_none() {
        0
    } else {
        frame.read_i16().unwrap_or(0)
    };

    SideBearingAndAdvance { bearing, advance }
}
