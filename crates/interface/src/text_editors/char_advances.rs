use std::collections::HashMap;

use crate::glyph_atlas::text_measure::TextMeasure;

use crate::text_editors::editor_painter::TAB_SPACES;

const ASCII_COUNT: usize = 128;

#[derive(Clone, Debug, PartialEq)]
pub struct CharAdvances {
    size_points: f32,
    measured: bool,
    ascii_points: [f32; ASCII_COUNT],
    other_points: HashMap<char, f32>,
}

impl CharAdvances {
    pub fn new(size_points: f32) -> Self {
        Self { size_points, measured: false, ascii_points: [0.0; ASCII_COUNT], other_points: HashMap::new() }
    }

    pub fn size_points(&self) -> f32 {
        self.size_points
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

        let tab_points = atlas.measure_width_points(TAB_SPACES, self.size_points);

        self.ascii_points['\t' as usize] = tab_points;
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

    pub fn digit_width(&self) -> f32 {
        self.ascii_points['0' as usize]
    }

    pub fn width_of_chars(&self, line: &str, column_chars: usize) -> f32 {
        line.chars().take(column_chars).map(|character| self.advance_of(character)).sum()
    }

    pub fn column_at(&self, line: &str, x_points: f32) -> usize {
        let mut edge = 0.0;

        for (column, character) in line.chars().enumerate() {
            let advance = self.advance_of(character);
            if x_points < edge + 0.5 * advance {
                return column;
            }

            edge += advance;
        }

        line.chars().count()
    }
}
