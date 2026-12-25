use std::collections::HashMap;

use crate::popup::menu_list_spec::MenuRow;

pub const ONSET_SECONDS: f64 = 0.2;
pub const LONG_MENU_ROWS: usize = 8;
pub const MOST_EARLY_ROWS: usize = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct ChosenRow {
    times: u32,
    last_turn: u64,
}

#[derive(Clone, Debug, Default)]
pub struct MenuChoiceMemory {
    chosen: HashMap<String, ChosenRow>,
    turn: u64,
}

impl MenuChoiceMemory {
    pub fn note_chosen(&mut self, key: &str) {
        self.turn += 1;

        let row = self.chosen.entry(key.to_owned()).or_default();

        row.times += 1;
        row.last_turn = self.turn;
    }

    pub fn early_rows_of(&self, rows: &[MenuRow]) -> Vec<String> {
        if rows.iter().filter(|row| row.is_choosable()).count() < LONG_MENU_ROWS {
            return Vec::new();
        }

        let mut known: Vec<(ChosenRow, &str)> = rows
            .iter()
            .filter(|row| row.is_choosable() && row.enabled)
            .filter_map(|row| Some((*self.chosen.get(&row.key)?, row.key.as_str())))
            .collect();

        known.sort_by(|(first, _), (second, _)| second.cmp(first));

        known.into_iter().take(MOST_EARLY_ROWS).map(|(_, key)| key.to_owned()).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MenuOnset {
    Waiting,
    Fading { since_seconds: f64, share: f32 },
    Shown,
}

impl MenuOnset {
    pub fn of_early_rows(early_rows: &[String]) -> Self {
        if early_rows.is_empty() { Self::Shown } else { Self::Waiting }
    }

    pub fn share(self) -> f32 {
        match self {
            Self::Waiting => 0.0,
            Self::Fading { share, .. } => share,
            Self::Shown => 1.0,
        }
    }

    pub fn is_fading(self) -> bool {
        self != Self::Shown
    }

    pub fn advanced_to(self, now_seconds: f64) -> Self {
        let since_seconds = match self {
            Self::Waiting => now_seconds,
            Self::Fading { since_seconds, .. } => since_seconds,
            Self::Shown => return Self::Shown,
        };
        let share = ((now_seconds - since_seconds) / ONSET_SECONDS).clamp(0.0, 1.0);

        if share >= 1.0 { Self::Shown } else { Self::Fading { since_seconds, share: share as f32 } }
    }
}
