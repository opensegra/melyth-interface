use melyth_interface_draw::point_rect::RegionPoint;

use crate::text_editors::char_advances::CharAdvances;
use crate::text_editors::console_snapshot::ConsoleLine;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScrollbackSpot {
    pub line: usize,
    pub column_chars: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShownRow {
    pub line: usize,
    pub start_chars: usize,
    pub end_chars: usize,
    pub top: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollbackSelection {
    pub anchor: ScrollbackSpot,
    pub cursor: ScrollbackSpot,
}

impl ScrollbackSelection {
    pub fn ordered(&self) -> (ScrollbackSpot, ScrollbackSpot) {
        (self.anchor.min(self.cursor), self.anchor.max(self.cursor))
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.cursor
    }

    pub fn chars_on_row(&self, row: &ShownRow) -> Option<(usize, usize)> {
        let (start, end) = self.ordered();
        if row.line < start.line || row.line > end.line {
            return None;
        }

        let from = if row.line == start.line { start.column_chars.max(row.start_chars) } else { row.start_chars };
        let to = if row.line == end.line { end.column_chars.min(row.end_chars) } else { row.end_chars };

        (from < to).then_some((from, to))
    }

    pub fn text_in(&self, scrollback: &[ConsoleLine]) -> String {
        let (start, end) = self.ordered();
        let mut copied = String::new();

        for line in start.line..=end.line.min(scrollback.len().saturating_sub(1)) {
            let Some(text) = scrollback.get(line).map(|shown| shown.text.as_str()) else { continue };

            let from = if line == start.line { start.column_chars } else { 0 };
            let to = if line == end.line { end.column_chars } else { usize::MAX };

            if line > start.line {
                copied.push('\n');
            }

            copied.extend(text.chars().skip(from).take(to.saturating_sub(from)));
        }

        copied
    }
}

pub fn wrapped_row_spans(text: &str, advances: &CharAdvances, width_points: f32) -> Vec<(usize, usize)> {
    let length = text.chars().count();
    if width_points <= 0.0 || length == 0 {
        return vec![(0, length)];
    }

    let mut rows = Vec::new();
    let mut start = 0;
    let mut row_width = 0.0;

    for (index, character) in text.chars().enumerate() {
        let advance = advances.advance_of(character);

        if row_width + advance > width_points && index > start {
            rows.push((start, index));
            start = index;
            row_width = 0.0;
        }

        row_width += advance;
    }

    rows.push((start, length));

    rows
}

pub fn spot_at(
    rows: &[ShownRow],
    point: RegionPoint,
    line_height: f32,
    text_left: f32,
    scrollback: &[ConsoleLine],
    advances: &CharAdvances,
) -> Option<ScrollbackSpot> {
    let highest = rows.iter().min_by(|first, second| first.top.total_cmp(&second.top))?;
    let lowest = rows.iter().max_by(|first, second| first.top.total_cmp(&second.top))?;
    let row = rows
        .iter()
        .find(|row| point.y >= row.top && point.y < row.top + line_height)
        .unwrap_or(if point.y < highest.top { highest } else { lowest });
    let text = scrollback.get(row.line).map_or("", |line| line.text.as_str());
    let row_text: String = text.chars().skip(row.start_chars).take(row.end_chars - row.start_chars).collect();
    let column = if point.y < highest.top {
        row.start_chars
    } else if point.y >= lowest.top + line_height {
        row.end_chars
    } else {
        row.start_chars + advances.column_at(&row_text, point.x - text_left)
    };

    Some(ScrollbackSpot { line: row.line, column_chars: column })
}
