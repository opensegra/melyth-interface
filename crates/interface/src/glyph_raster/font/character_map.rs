use std::ops::Range;

use ttf_parser::PlatformId;
use ttf_parser::cmap::{Subtable, Table};

use super::sfnt_table_directory::{SfntTableDirectory, TAG_CMAP};

const MICROSOFT_UNICODE_BMP: u16 = 1;
const MICROSOFT_UNICODE_FULL: u16 = 10;
const APPLE_UNICODE_32: u16 = 4;

#[derive(Clone, Debug)]
pub struct UnicodeCharacterMap {
    table: Range<usize>,
    subtable_index: u16,
}

impl UnicodeCharacterMap {
    pub fn select(font_bytes: &[u8], directory: &SfntTableDirectory) -> Option<Self> {
        let table = directory.find(TAG_CMAP)?;
        let subtables = Table::parse(font_bytes.get(table.clone())?)?.subtables;
        let unicode_indices: Vec<u16> = (0..subtables.len())
            .filter(|&index| subtables.get(index).is_some_and(|subtable| is_unicode_encoding(&subtable)))
            .collect();
        let full_repertoire = unicode_indices.iter().rev().copied().find(|&index| {
            subtables.get(index).is_some_and(|subtable| {
                matches!(
                    (subtable.platform_id, subtable.encoding_id),
                    (PlatformId::Windows, MICROSOFT_UNICODE_FULL) | (PlatformId::Unicode, APPLE_UNICODE_32)
                )
            })
        });
        let subtable_index = full_repertoire.or_else(|| unicode_indices.last().copied())?;

        Some(Self { table, subtable_index })
    }

    fn subtable<'a>(&self, font_bytes: &'a [u8]) -> Option<Subtable<'a>> {
        Table::parse(font_bytes.get(self.table.clone())?)?.subtables.get(self.subtable_index)
    }

    pub fn glyph_index(&self, font_bytes: &[u8], character_code: u32, glyph_count: u32) -> u32 {
        let glyph = self
            .subtable(font_bytes)
            .and_then(|subtable| subtable.glyph_index(character_code))
            .map_or(0, |glyph| u32::from(glyph.0));

        if glyph >= glyph_count { 0 } else { glyph }
    }

    pub fn mapped_characters(&self, font_bytes: &[u8], glyph_count: u32) -> Vec<(u32, u32)> {
        let Some(subtable) = self.subtable(font_bytes) else {
            return Vec::new();
        };

        let mut character_codes = Vec::new();

        subtable.codepoints(|character_code| character_codes.push(character_code));
        character_codes.sort_unstable();
        character_codes.dedup();

        character_codes
            .into_iter()
            .filter_map(|character_code| {
                let glyph = subtable.glyph_index(character_code).map_or(0, |glyph| u32::from(glyph.0));
                (glyph != 0 && glyph < glyph_count).then_some((character_code, glyph))
            })
            .collect()
    }
}

fn is_unicode_encoding(subtable: &Subtable<'_>) -> bool {
    match subtable.platform_id {
        PlatformId::Unicode | PlatformId::Iso => true,
        PlatformId::Windows => matches!(subtable.encoding_id, MICROSOFT_UNICODE_BMP | MICROSOFT_UNICODE_FULL),
        _ => false,
    }
}
