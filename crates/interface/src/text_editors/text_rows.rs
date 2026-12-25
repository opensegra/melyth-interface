use crate::text_editors::char_advances::CharAdvances;
use crate::text_editors::console_scrollback::wrapped_row_spans;
use crate::text_editors::text_buffer::{CharacterTextPosition, TextBuffer};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextRow {
    pub line: usize,
    pub start_chars: usize,
    pub end_chars: usize,
}

impl TextRow {
    pub fn starts_its_line(&self) -> bool {
        self.start_chars == 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextRows {
    rows: Vec<TextRow>,
    first_of_line: Vec<usize>,
}

impl Default for TextRows {
    fn default() -> Self {
        Self { rows: vec![TextRow { line: 0, start_chars: 0, end_chars: 0 }], first_of_line: vec![0] }
    }
}

impl TextRows {
    pub fn of_buffer(buffer: &TextBuffer, advances: &CharAdvances, width_points: f32, wraps: bool) -> Self {
        let mut rows = Vec::new();
        let mut first_of_line = Vec::with_capacity(buffer.line_count());

        for line in 0..buffer.line_count() {
            first_of_line.push(rows.len());

            if !wraps {
                rows.push(TextRow { line, start_chars: 0, end_chars: buffer.line_length_chars(line) });
                continue;
            }

            for (start_chars, end_chars) in wrapped_row_spans(buffer.line(line), advances, width_points) {
                rows.push(TextRow { line, start_chars, end_chars });
            }
        }

        if rows.is_empty() {
            return Self::default();
        }

        Self { rows, first_of_line }
    }

    pub fn count(&self) -> usize {
        self.rows.len()
    }

    pub fn row(&self, index: usize) -> TextRow {
        self.rows.get(index).copied().unwrap_or(TextRow { line: 0, start_chars: 0, end_chars: 0 })
    }

    pub fn row_of(&self, position: CharacterTextPosition) -> usize {
        let mut found = self.first_of_line.get(position.line).copied().unwrap_or(0);

        while let Some(next) = self.rows.get(found + 1) {
            if next.line != position.line || next.start_chars > position.column_chars {
                break;
            }

            found += 1;
        }

        found
    }

    pub fn position_in(&self, index: usize, column_chars: usize) -> CharacterTextPosition {
        let row = self.row(index);

        CharacterTextPosition::new(row.line, column_chars.clamp(row.start_chars, row.end_chars))
    }
}
