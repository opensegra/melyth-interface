use std::collections::HashMap;

use crate::glyph_atlas::text_measure::TextMeasure;

const ASCII_COUNT: usize = 128;
pub const DEFAULT_TAB_WIDTH: usize = 4;

pub fn next_column(character: char, column: usize, tab_width: usize) -> usize {
    match character {
        '\t' => column + tab_width - column % tab_width,
        _ => column + 1,
    }
}

pub fn column_after(characters: impl Iterator<Item = char>, start_column: usize, tab_width: usize) -> usize {
    characters.fold(start_column, |column, character| next_column(character, column, tab_width))
}

pub fn with_tabs_as_spaces(line: &str, start_column: usize, tab_width: usize) -> String {
    if !line.contains('\t') {
        return line.to_owned();
    }

    let mut shown = String::with_capacity(line.len() + tab_width);
    let mut column = start_column;

    for character in line.chars() {
        let next = next_column(character, column, tab_width);

        match character {
            '\t' => shown.extend(std::iter::repeat_n(' ', next - column)),
            _ => shown.push(character),
        }

        column = next;
    }

    shown
}

#[derive(Clone, Debug, PartialEq)]
pub struct CharAdvances {
    size_points: f32,
    tab_width: usize,
    measured: bool,
    ascii_points: [f32; ASCII_COUNT],
    other_points: HashMap<char, f32>,
}

impl CharAdvances {
    pub fn new(size_points: f32) -> Self {
        Self {
            size_points,
            tab_width: DEFAULT_TAB_WIDTH,
            measured: false,
            ascii_points: [0.0; ASCII_COUNT],
            other_points: HashMap::new(),
        }
    }

    pub fn resized(&self, size_points: f32) -> Self {
        Self { tab_width: self.tab_width, ..Self::new(size_points) }
    }

    pub fn size_points(&self) -> f32 {
        self.size_points
    }

    pub fn tab_width(&self) -> usize {
        self.tab_width
    }

    pub fn set_tab_width(&mut self, tab_width: usize) {
        self.tab_width = tab_width.max(1);
    }

    pub fn measure_ascii(&mut self, atlas: &mut TextMeasure) {
        if self.measured {
            return;
        }

        let mut buffer = [0_u8; 4];

        for (code, advance) in self.ascii_points.iter_mut().enumerate() {
            let Some(character) = char::from_u32(code as u32).filter(|character| !character.is_control()) else {
                continue;
            };

            *advance = atlas.measure_width_points(character.encode_utf8(&mut buffer), self.size_points);
        }

        self.measured = true;
    }

    pub fn measure_line(&mut self, atlas: &mut TextMeasure, line: &str) {
        if line.is_ascii() {
            return;
        }

        let mut buffer = [0_u8; 4];

        for character in line.chars().filter(|character| !character.is_ascii()) {
            if self.other_points.contains_key(&character) {
                continue;
            }

            let advance = atlas.measure_width_points(character.encode_utf8(&mut buffer), self.size_points);

            self.other_points.insert(character, advance);
        }
    }

    pub fn measured_glyph_count(&self) -> usize {
        self.other_points.len() + usize::from(self.measured)
    }

    pub fn advance_of(&self, character: char) -> f32 {
        if character.is_ascii() {
            return self.ascii_points[character as usize];
        }

        self.other_points.get(&character).copied().unwrap_or(self.ascii_points['M' as usize])
    }

    pub fn advances_in<'line>(&'line self, line: &'line str) -> impl Iterator<Item = f32> + 'line {
        let mut column = 0;

        line.chars().map(move |character| {
            let next = next_column(character, column, self.tab_width);
            let advance = match character {
                '\t' => (next - column) as f32 * self.advance_of(' '),
                _ => self.advance_of(character),
            };

            column = next;

            advance
        })
    }

    pub fn digit_width(&self) -> f32 {
        self.ascii_points['0' as usize]
    }

    pub fn width_of_chars(&self, line: &str, column_chars: usize) -> f32 {
        self.advances_in(line).take(column_chars).sum()
    }

    pub fn column_at(&self, line: &str, x_points: f32) -> usize {
        self.column_in_row(line, (0, line.chars().count()), x_points)
    }

    pub fn column_in_row(&self, line: &str, row_chars: (usize, usize), x_points: f32) -> usize {
        let (start_chars, end_chars) = row_chars;
        let mut edge = 0.0;

        for (column, advance) in self.advances_in(line).enumerate().take(end_chars).skip(start_chars) {
            if x_points < edge + 0.5 * advance {
                return column;
            }

            edge += advance;
        }

        end_chars
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_reaches_the_next_tab_stop() {
        assert_eq!(with_tabs_as_spaces("a\tb", 0, 4), "a   b");
        assert_eq!(with_tabs_as_spaces("\tb", 0, 8), "        b");
        assert_eq!(with_tabs_as_spaces("\tb", 3, 4), " b");
        assert_eq!(column_after("ab\t".chars(), 0, 4), 4);
    }

    #[test]
    fn a_new_size_keeps_the_tab_width() {
        let mut advances = CharAdvances::new(12.0);

        advances.set_tab_width(8);

        assert_eq!(advances.resized(20.0).tab_width(), 8);
    }
}
