use crate::hit_path::hit_list::TextEditing;
use crate::hit_path::region_event::KeyModifiers;

use crate::interface_widgets::text_cursor_steps::{CursorJump, stepped_cursor, word_bounds_at};
use crate::interface_widgets::text_undo_stack::TextUndoStack;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextKeyOutcome {
    Edited,
    Committed,
    Cancelled,
    Ignored,
}

pub fn begin_text_editing(text: String) -> TextEditing {
    let length_chars = text.chars().count();

    TextEditing { widget: None, text, cursor_chars: length_chars, selection_start_chars: Some(0) }
}

pub fn apply_text_key(editing: &mut TextEditing, key: &str, modifiers: KeyModifiers) -> TextKeyOutcome {
    let mut untracked = TextUndoStack::default();

    apply_text_key_tracking_undo(editing, &mut untracked, key, modifiers)
}

pub fn apply_text_key_tracking_undo(
    editing: &mut TextEditing,
    undo: &mut TextUndoStack,
    key: &str,
    modifiers: KeyModifiers,
) -> TextKeyOutcome {
    let shortcut = modifiers.command || modifiers.control;
    let jump = CursorJump::of_modifiers(modifiers);

    match key {
        "return" | "enter" => TextKeyOutcome::Committed,
        "escape" => TextKeyOutcome::Cancelled,
        "delete" => {
            delete_towards(editing, false, jump);
            undo.push_step(&editing.text, editing.cursor_chars);

            TextKeyOutcome::Edited
        }
        "forward_delete" => {
            delete_towards(editing, true, jump);
            undo.push_step(&editing.text, editing.cursor_chars);

            TextKeyOutcome::Edited
        }
        "left" => move_text_cursor(editing, false, jump, modifiers.shift),
        "right" => move_text_cursor(editing, true, jump, modifiers.shift),
        "home" | "page_up" => move_text_cursor(editing, false, CursorJump::ToTextEnd, modifiers.shift),
        "end" | "page_down" => move_text_cursor(editing, true, CursorJump::ToTextEnd, modifiers.shift),
        "a" if shortcut => {
            select_all_text(editing);

            TextKeyOutcome::Edited
        }
        "z" if shortcut => step_undo(editing, undo, modifiers.shift),
        _ => TextKeyOutcome::Ignored,
    }
}

pub fn insert_typed_text(editing: &mut TextEditing, typed: &str) {
    let mut untracked = TextUndoStack::default();

    insert_typed_text_tracking_undo(editing, &mut untracked, typed, false);
}

pub fn insert_typed_text_tracking_undo(
    editing: &mut TextEditing,
    undo: &mut TextUndoStack,
    typed: &str,
    swaps_comma_for_period: bool,
) {
    let written = if swaps_comma_for_period { typed.replace(',', ".") } else { typed.to_owned() };

    delete_selected_text(editing);

    let byte_index = byte_index_of_char(&editing.text, editing.cursor_chars);

    editing.text.insert_str(byte_index, &written);
    editing.cursor_chars += written.chars().count();

    undo.push_step(&editing.text, editing.cursor_chars);
}

pub fn select_word_at_cursor(editing: &mut TextEditing) -> bool {
    if selected_char_range(editing).is_some() {
        return false;
    }

    let letters: Vec<char> = editing.text.chars().collect();
    let (start_chars, end_chars) = word_bounds_at(&letters, editing.cursor_chars);

    if start_chars == end_chars {
        return false;
    }

    let anchors_right = end_chars == letters.len() && start_chars != 0;

    editing.selection_start_chars = Some(if anchors_right { end_chars } else { start_chars });
    editing.cursor_chars = if anchors_right { start_chars } else { end_chars };

    true
}

pub fn selected_char_range(editing: &TextEditing) -> Option<(usize, usize)> {
    let anchor = editing.selection_start_chars?;
    if anchor == editing.cursor_chars {
        return None;
    }

    Some((anchor.min(editing.cursor_chars), anchor.max(editing.cursor_chars)))
}

fn step_undo(editing: &mut TextEditing, undo: &mut TextUndoStack, forward: bool) -> TextKeyOutcome {
    let Some((text, cursor_chars)) = undo.stepped(forward) else {
        return TextKeyOutcome::Ignored;
    };

    editing.text = text;
    editing.cursor_chars = cursor_chars.min(editing.text.chars().count());
    editing.selection_start_chars = None;

    TextKeyOutcome::Edited
}

fn select_all_text(editing: &mut TextEditing) {
    editing.selection_start_chars = Some(0);
    editing.cursor_chars = editing.text.chars().count();
}

fn delete_towards(editing: &mut TextEditing, forward: bool, jump: CursorJump) {
    if delete_selected_text(editing) {
        return;
    }

    let letters: Vec<char> = editing.text.chars().collect();
    let reached = stepped_cursor(&letters, editing.cursor_chars, forward, jump);
    let (start_chars, end_chars) =
        if forward { (editing.cursor_chars, reached) } else { (reached, editing.cursor_chars) };

    if start_chars == end_chars {
        return;
    }

    remove_char_range(editing, start_chars, end_chars);
    editing.cursor_chars = start_chars;
}

fn delete_selected_text(editing: &mut TextEditing) -> bool {
    let Some((start_chars, end_chars)) = selected_char_range(editing) else {
        editing.selection_start_chars = None;
        return false;
    };

    remove_char_range(editing, start_chars, end_chars);
    editing.cursor_chars = start_chars;
    editing.selection_start_chars = None;

    true
}

fn move_text_cursor(
    editing: &mut TextEditing,
    forward: bool,
    jump: CursorJump,
    extend_selection: bool,
) -> TextKeyOutcome {
    let letters: Vec<char> = editing.text.chars().collect();
    let selection = selected_char_range(editing);
    let target_chars = match (selection, extend_selection, jump) {
        (Some((start_chars, _)), false, CursorJump::OneCharacter) if !forward => start_chars,
        (Some((_, end_chars)), false, CursorJump::OneCharacter) if forward => end_chars,
        _ => stepped_cursor(&letters, editing.cursor_chars, forward, jump),
    };

    if extend_selection {
        editing.selection_start_chars.get_or_insert(editing.cursor_chars);
    } else {
        editing.selection_start_chars = None;
    }

    editing.cursor_chars = target_chars;

    TextKeyOutcome::Edited
}

fn remove_char_range(editing: &mut TextEditing, start_chars: usize, end_chars: usize) {
    let start_byte = byte_index_of_char(&editing.text, start_chars);
    let end_byte = byte_index_of_char(&editing.text, end_chars);

    editing.text.replace_range(start_byte..end_byte, "");
}

fn byte_index_of_char(text: &str, chars: usize) -> usize {
    text.char_indices().nth(chars).map_or(text.len(), |(byte_index, _)| byte_index)
}
