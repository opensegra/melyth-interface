use crate::hit_path::region_event::KeyModifiers;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorJump {
    OneCharacter,
    ToWordEdge,
    ToTextEnd,
}

impl CursorJump {
    pub fn of_modifiers(modifiers: KeyModifiers) -> Self {
        if modifiers.command {
            return Self::ToTextEnd;
        }

        if modifiers.option {
            return Self::ToWordEdge;
        }

        Self::OneCharacter
    }
}

fn is_word_character(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

pub fn word_bounds_at(letters: &[char], position_chars: usize) -> (usize, usize) {
    let at = position_chars.min(letters.len());
    let looked_at = at.min(letters.len().saturating_sub(1));
    let Some(kind) = letters.get(looked_at).copied().map(is_word_character) else {
        return (at, at);
    };

    let mut start = looked_at;
    let mut end = looked_at;

    while start > 0 && letters.get(start - 1).copied().map(is_word_character) == Some(kind) {
        start -= 1;
    }

    while end < letters.len() && letters.get(end).copied().map(is_word_character) == Some(kind) {
        end += 1;
    }

    (start, end)
}

pub fn stepped_cursor(letters: &[char], position_chars: usize, forward: bool, jump: CursorJump) -> usize {
    match (jump, forward) {
        (CursorJump::ToTextEnd, true) => letters.len(),
        (CursorJump::ToTextEnd, false) => 0,
        (CursorJump::OneCharacter, true) => (position_chars + 1).min(letters.len()),
        (CursorJump::OneCharacter, false) => position_chars.saturating_sub(1),
        (CursorJump::ToWordEdge, true) => next_word_edge(letters, position_chars),
        (CursorJump::ToWordEdge, false) => previous_word_edge(letters, position_chars),
    }
}

fn next_word_edge(letters: &[char], position_chars: usize) -> usize {
    let mut at = position_chars;

    while at < letters.len() && !letters.get(at).copied().is_some_and(is_word_character) {
        at += 1;
    }

    while at < letters.len() && letters.get(at).copied().is_some_and(is_word_character) {
        at += 1;
    }

    at
}

fn previous_word_edge(letters: &[char], position_chars: usize) -> usize {
    let mut at = position_chars.min(letters.len());

    while at > 0 && !letters.get(at - 1).copied().is_some_and(is_word_character) {
        at -= 1;
    }

    while at > 0 && letters.get(at - 1).copied().is_some_and(is_word_character) {
        at -= 1;
    }

    at
}
