use crate::text_editors::text_editor_snapshot::TextSpot;

pub const INDENT_COLUMNS: usize = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CharacterTextPosition {
    pub line: usize,
    pub column_chars: usize,
}

impl CharacterTextPosition {
    pub const fn new(line: usize, column_chars: usize) -> Self {
        Self { line, column_chars }
    }
}

pub fn byte_index_of_char(text: &str, chars: usize) -> usize {
    text.char_indices().nth(chars).map_or(text.len(), |(byte_index, _)| byte_index)
}

pub fn char_index_of_byte(text: &str, bytes: usize) -> usize {
    text.char_indices().take_while(|(byte_index, _)| *byte_index < bytes).count()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextBuffer {
    lines: Vec<String>,
    cursor: CharacterTextPosition,
    anchor: CharacterTextPosition,
    revision: u64,
}

impl Default for TextBuffer {
    fn default() -> Self {
        Self::from_text("")
    }
}

impl TextBuffer {
    pub fn from_text(text: &str) -> Self {
        let mut lines: Vec<String> = text.split('\n').map(|line| line.trim_end_matches('\r').to_owned()).collect();

        if lines.is_empty() {
            lines.push(String::new());
        }

        Self { lines, cursor: CharacterTextPosition::default(), anchor: CharacterTextPosition::default(), revision: 0 }
    }

    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn line(&self, index: usize) -> &str {
        self.lines.get(index).map_or("", String::as_str)
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn cursor(&self) -> CharacterTextPosition {
        self.cursor
    }

    pub fn line_length_chars(&self, index: usize) -> usize {
        self.line(index).chars().count()
    }

    pub fn selection(&self) -> Option<(CharacterTextPosition, CharacterTextPosition)> {
        if self.anchor == self.cursor {
            return None;
        }

        Some((self.anchor.min(self.cursor), self.anchor.max(self.cursor)))
    }

    pub fn selected_text(&self) -> Option<String> {
        let (start, end) = self.selection()?;

        Some(self.text_between(start, end))
    }

    pub fn clamped(&self, position: CharacterTextPosition) -> CharacterTextPosition {
        let line = position.line.min(self.lines.len().saturating_sub(1));

        CharacterTextPosition::new(line, position.column_chars.min(self.line_length_chars(line)))
    }

    pub fn byte_column_of(&self, position: CharacterTextPosition) -> usize {
        byte_index_of_char(self.line(position.line), position.column_chars)
    }

    pub fn position_of_spot(&self, spot: TextSpot) -> CharacterTextPosition {
        let line = spot.line.min(self.lines.len().saturating_sub(1));

        CharacterTextPosition::new(line, char_index_of_byte(self.line(line), spot.column_bytes))
    }

    pub fn place_caret(&mut self, caret: TextSpot, anchor: TextSpot) {
        self.cursor = self.position_of_spot(caret);
        self.anchor = self.position_of_spot(anchor);
    }

    pub fn replace_text(&mut self, text: &str) {
        let revision = self.revision;
        let caret = self.cursor;
        let anchor = self.anchor;

        *self = Self::from_text(text);
        self.cursor = self.clamped(caret);
        self.anchor = self.clamped(anchor);
        self.revision = revision + 1;
    }

    fn text_between(&self, start: CharacterTextPosition, end: CharacterTextPosition) -> String {
        if start.line == end.line {
            return self
                .line(start.line)
                .chars()
                .skip(start.column_chars)
                .take(end.column_chars - start.column_chars)
                .collect();
        }

        let mut copied: String = self.line(start.line).chars().skip(start.column_chars).collect();

        for line in start.line + 1..end.line {
            copied.push('\n');
            copied.push_str(self.line(line));
        }

        copied.push('\n');
        copied.extend(self.line(end.line).chars().take(end.column_chars));

        copied
    }
}
