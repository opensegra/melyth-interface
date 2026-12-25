use crate::hit_path::region_event::KeyModifiers;

use crate::text_editors::text_operator_ids::{TextDeleteStep, TextMoveStep, TextOperator};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextKeyOutcome {
    Ignored,
    Unfocus,
    Operators(Vec<TextOperator>),
}

fn one(operator: TextOperator) -> TextKeyOutcome {
    TextKeyOutcome::Operators(vec![operator])
}

fn cut() -> TextKeyOutcome {
    TextKeyOutcome::Operators(vec![TextOperator::Copy, TextOperator::Cut])
}

fn holds_shortcut(modifiers: KeyModifiers) -> bool {
    modifiers.command || modifiers.control
}

fn steps_by_word(modifiers: KeyModifiers) -> bool {
    holds_shortcut(modifiers) || modifiers.option
}

fn moved(step: TextMoveStep, modifiers: KeyModifiers) -> TextKeyOutcome {
    one(TextOperator::Move { step, extends_selection: modifiers.shift })
}

fn move_step_of(key: &str, modifiers: KeyModifiers, page_lines: usize) -> Option<TextMoveStep> {
    let shortcut = holds_shortcut(modifiers);

    match key {
        "left" if steps_by_word(modifiers) => Some(TextMoveStep::PreviousWord),
        "left" => Some(TextMoveStep::PreviousCharacter),
        "right" if steps_by_word(modifiers) => Some(TextMoveStep::NextWord),
        "right" => Some(TextMoveStep::NextCharacter),
        "up" if !(shortcut && modifiers.shift) => Some(TextMoveStep::PreviousLine),
        "down" if !(shortcut && modifiers.shift) => Some(TextMoveStep::NextLine),
        "home" if shortcut => Some(TextMoveStep::FileTop),
        "home" => Some(TextMoveStep::LineBegin),
        "end" if shortcut => Some(TextMoveStep::FileBottom),
        "end" => Some(TextMoveStep::LineEnd),
        "page_up" => Some(TextMoveStep::PreviousPage { lines: page_lines }),
        "page_down" => Some(TextMoveStep::NextPage { lines: page_lines }),
        _ => None,
    }
}

fn shortcut_outcome(key: &str, modifiers: KeyModifiers) -> TextKeyOutcome {
    match key {
        "a" if modifiers.shift => one(TextOperator::SelectLine),
        "a" => one(TextOperator::SelectAll),
        "c" => one(TextOperator::Copy),
        "x" => cut(),
        "v" => one(TextOperator::Paste { text: None }),
        "d" => one(TextOperator::DuplicateLine),
        "/" => one(TextOperator::CommentToggle),
        "e" => one(TextOperator::Move { step: TextMoveStep::LineEnd, extends_selection: false }),
        "f" => one(TextOperator::StartFind),
        "g" => one(TextOperator::FindSetSelected),
        "h" => one(TextOperator::Replace { every_match: false }),
        "up" if modifiers.shift => one(TextOperator::MoveLines { upwards: true }),
        "down" if modifiers.shift => one(TextOperator::MoveLines { upwards: false }),
        _ => TextKeyOutcome::Ignored,
    }
}

fn option_outcome(key: &str) -> TextKeyOutcome {
    match key {
        "n" => one(TextOperator::New),
        "o" => one(TextOperator::Open),
        "r" => one(TextOperator::Reload),
        "s" => one(TextOperator::Save),
        "p" => one(TextOperator::RunScript),
        _ => TextKeyOutcome::Ignored,
    }
}

pub fn apply_text_editor_key(key: &str, modifiers: KeyModifiers, page_lines: usize) -> TextKeyOutcome {
    let shortcut = holds_shortcut(modifiers);
    let by_word = steps_by_word(modifiers);

    if let Some(step) = move_step_of(key, modifiers, page_lines) {
        return moved(step, modifiers);
    }

    match key {
        "escape" => TextKeyOutcome::Unfocus,
        "return" => one(TextOperator::LineBreak),
        "delete" if by_word => one(TextOperator::Delete { step: TextDeleteStep::PreviousWord }),
        "delete" => one(TextOperator::Delete { step: TextDeleteStep::PreviousCharacter }),
        "forward_delete" if modifiers.shift => cut(),
        "forward_delete" if by_word => one(TextOperator::Delete { step: TextDeleteStep::NextWord }),
        "forward_delete" => one(TextOperator::Delete { step: TextDeleteStep::NextCharacter }),
        "tab" if modifiers.shift => one(TextOperator::Unindent),
        "tab" => one(TextOperator::IndentOrAutocomplete),
        _ if shortcut => shortcut_outcome(key, modifiers),
        _ if modifiers.option => option_outcome(key),
        _ => TextKeyOutcome::Ignored,
    }
}
