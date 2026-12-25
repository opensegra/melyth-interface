use std::collections::HashSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct MenuAccelerator {
    pub key: char,
    pub offset: i64,
}

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct MenuAcceleratorRow {
    pub title: String,
    pub is_toggle: bool,
}

impl MenuAcceleratorRow {
    pub fn new(title: &str, is_toggle: bool) -> Self {
        Self { title: title.to_owned(), is_toggle }
    }
}

pub struct MenuAccelerators;

const LETTER_COUNT: usize = 26;

impl MenuAccelerators {
    pub fn keys_for(titles: &[Option<String>]) -> Vec<Option<MenuAccelerator>> {
        let rows: Vec<Option<MenuAcceleratorRow>> =
            titles.iter().map(|title| title.as_deref().map(|title| MenuAcceleratorRow::new(title, false))).collect();

        Self::keys_for_rows(&rows)
    }

    pub fn keys_for_rows(rows: &[Option<MenuAcceleratorRow>]) -> Vec<Option<MenuAccelerator>> {
        let mut taken: HashSet<char> = HashSet::new();
        let mut accelerators: Vec<Option<MenuAccelerator>> = vec![None; rows.len()];
        let mut missing = 0;

        for initials_only in [true, false] {
            for (index, row) in rows.iter().enumerate() {
                if accelerators[index].is_some() {
                    continue;
                }

                let Some(row) = row else { continue };

                if row.title.is_empty() || (initials_only && row.is_toggle) {
                    continue;
                }

                let letters: Vec<char> = row.title.to_lowercase().chars().collect();
                let candidates: Vec<usize> = if initials_only {
                    (0..letters.len())
                        .filter(|position| *position == 0 || !Self::is_key_letter(letters[position - 1]))
                        .collect()
                } else {
                    (0..letters.len()).collect()
                };
                let found = candidates
                    .into_iter()
                    .find(|position| Self::is_key_letter(letters[*position]) && !taken.contains(&letters[*position]));
                let Some(found) = found else {
                    missing += 1;
                    continue;
                };

                taken.insert(letters[found]);
                accelerators[index] = Some(MenuAccelerator { key: letters[found], offset: found as i64 });

                if taken.len() == LETTER_COUNT {
                    return accelerators;
                }
            }

            if missing == 0 {
                break;
            }
        }

        accelerators
    }

    fn is_key_letter(character: char) -> bool {
        character.is_ascii_alphabetic()
    }
}
