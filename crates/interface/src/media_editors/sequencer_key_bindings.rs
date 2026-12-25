use melyth_action_values::operator_connection::OperatorId;
use std::collections::HashMap;
use std::sync::LazyLock;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::KeyModifiers;
use crate::media_editors::media_editor_operators::{MediaEditorOperator, PREVIEW_GHOST_BORDER_PREFIX};
use crate::media_editors::sequencer_preview_view::SequencerViewNavigation;
use melyth_actions::keymap::keymap_binding::BlenderKeymap;
use melyth_actions::keymap::shortcut::ModifierFlags;
use melyth_foundation::names::name_words::leads_with;
use melyth_foundation::names::name_words::words_after;

pub const SEQUENCER_SCOPE: &str = "Sequencer";
pub const PREVIEW_SCOPE: &str = "Preview";
pub const EDITOR_SCOPE: &str = "Video Sequence Editor";

const TEXT_EDIT_MODE_TOGGLE: &str = OperatorId::SEQUENCER_TEXT_EDIT_MODE_TOGGLE.idname();

fn edits_a_text_strip(operation: &str) -> bool {
    let edits_text =
        words_after(operation, &["sequencer"], '.').is_some_and(|operator| leads_with(operator, &["text"], '_'));

    edits_text && operation != TEXT_EDIT_MODE_TOGGLE
}

const NAMED_KEYS: [(&str, &str); 10] = [
    ("up", "\u{F700}"),
    ("down", "\u{F701}"),
    ("left", "\u{F702}"),
    ("right", "\u{F703}"),
    ("home", "\u{F729}"),
    ("end", "\u{F72B}"),
    ("forward_delete", "\u{F728}"),
    ("delete", "\u{7F}"),
    ("tab", "\u{9}"),
    ("return", "\u{D}"),
];

fn keymap_key_of(pressed_key: &str) -> String {
    let lowered = pressed_key.to_ascii_lowercase();

    NAMED_KEYS
        .iter()
        .find(|(named, _)| *named == lowered)
        .map_or(lowered, |(_, character)| (*character).to_owned())
}

fn flags_of(modifiers: KeyModifiers) -> ModifierFlags {
    [
        (modifiers.shift, ModifierFlags::SHIFT),
        (modifiers.control, ModifierFlags::CONTROL),
        (modifiers.option, ModifierFlags::OPTION),
        (modifiers.command, ModifierFlags::COMMAND),
    ]
    .into_iter()
    .filter(|(held, _)| *held)
    .fold(ModifierFlags::NONE, |flags, (_, flag)| flags.union(flag))
}

#[derive(Clone, Debug, PartialEq)]
pub enum SequencerKeyOperation {
    DrawPreviewBorder,
    Navigate(SequencerViewNavigation),
    Run(PressedOperation),
}

fn parse_key_operation(operation_text: &str) -> Option<SequencerKeyOperation> {
    if operation_text == PREVIEW_GHOST_BORDER_PREFIX.trim_end_matches(':') {
        return Some(SequencerKeyOperation::DrawPreviewBorder);
    }
    if let Some(navigation) = SequencerViewNavigation::parse(operation_text) {
        return Some(SequencerKeyOperation::Navigate(navigation));
    }
    if let Some(operator) = MediaEditorOperator::parse(operation_text) {
        return Some(SequencerKeyOperation::Run(PressedOperation::MediaEditor(operator)));
    }

    PressedOperation::parsed(operation_text).map(SequencerKeyOperation::Run)
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct BoundKey {
    scope: String,
    key: String,
    modifiers: u64,
}

static SEQUENCER_KEYS: LazyLock<HashMap<BoundKey, SequencerKeyOperation>> = LazyLock::new(|| {
    let mut bound: HashMap<BoundKey, SequencerKeyOperation> = HashMap::new();

    for line in BlenderKeymap::table().lines() {
        let mut columns = line.split('\t');
        let Some(scope) = columns.next() else { continue };
        if ![SEQUENCER_SCOPE, PREVIEW_SCOPE, EDITOR_SCOPE].contains(&scope) {
            continue;
        }

        let Some(operation) = columns.next() else { continue };
        if edits_a_text_strip(operation) {
            continue;
        }

        let mut rest = columns.skip(2);
        let Some(key) = rest.next() else { continue };

        let written_modifiers = rest.next().unwrap_or_default();
        if written_modifiers.split(' ').any(|name| name == "double" || name == "drag") {
            continue;
        }

        let modifiers = ModifierFlags::named(written_modifiers).subtracting(ModifierFlags::NUMERIC_PAD).raw_value;
        let bound_key = BoundKey { scope: scope.to_owned(), key: decoded_key(key), modifiers };
        let Some(key_operation) = parse_key_operation(operation) else { continue };

        bound.entry(bound_key).or_insert(key_operation);
    }

    bound
});

fn decoded_key(written: &str) -> String {
    let Some(digits) = words_after(written, &["U"], '+') else {
        return written.to_owned();
    };
    let Ok(code) = u32::from_str_radix(digits, 16) else { return written.to_owned() };

    char::from_u32(code).map_or_else(|| written.to_owned(), |key| key.to_string())
}

pub fn sequencer_key_operation(
    scopes: &[&str],
    pressed_key: &str,
    modifiers: KeyModifiers,
) -> Option<SequencerKeyOperation> {
    let key = keymap_key_of(pressed_key);
    let flags = flags_of(modifiers).raw_value;

    scopes.iter().find_map(|scope| {
        SEQUENCER_KEYS.get(&BoundKey { scope: (*scope).to_owned(), key: key.clone(), modifiers: flags }).cloned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::operator_connection::choice::OperatorChoice;
    use melyth_action_values::operator_connection::choice_words::ChoiceWord;

    fn pressed(key: &str, modifiers: KeyModifiers) -> Option<SequencerKeyOperation> {
        sequencer_key_operation(&[SEQUENCER_SCOPE, EDITOR_SCOPE], key, modifiers)
    }

    fn running(operator: OperatorId, word: Option<ChoiceWord>) -> Option<SequencerKeyOperation> {
        let choice = word.map_or_else(OperatorChoice::default, OperatorChoice::of_word);

        Some(SequencerKeyOperation::Run(PressedOperation::of_choice(operator, choice)))
    }

    fn navigating(navigation: SequencerViewNavigation) -> Option<SequencerKeyOperation> {
        Some(SequencerKeyOperation::Navigate(navigation))
    }

    #[test]
    fn home_frames_every_strip_in_the_timeline() {
        assert_eq!(pressed("home", KeyModifiers::default()), navigating(SequencerViewNavigation::FrameAll));
    }

    #[test]
    fn the_preview_scope_frames_the_preview_with_the_same_key() {
        let framed = sequencer_key_operation(&[PREVIEW_SCOPE, EDITOR_SCOPE], "home", KeyModifiers::default());

        assert_eq!(framed, navigating(SequencerViewNavigation::FitPreviewInWindow));
    }

    #[test]
    fn the_numpad_rows_answer_without_a_numpad_flag_the_host_never_sends() {
        assert_eq!(pressed(".", KeyModifiers::default()), navigating(SequencerViewNavigation::FrameSelected));
        assert_eq!(pressed("0", KeyModifiers::default()), navigating(SequencerViewNavigation::GoToCurrentFrame));
    }

    #[test]
    fn a_modified_row_needs_its_modifier() {
        let shifted = KeyModifiers { shift: true, ..KeyModifiers::default() };

        assert_eq!(pressed("k", KeyModifiers::default()), running(OperatorId::SEQUENCER_SPLIT, None));
        assert_eq!(pressed("k", shifted), running(OperatorId::SEQUENCER_SPLIT, Some(ChoiceWord::Hard)));
    }

    #[test]
    fn a_key_the_sequencer_does_not_bind_answers_nothing() {
        assert_eq!(pressed("q", KeyModifiers::default()), None);
    }

    #[test]
    fn the_editor_scope_is_read_as_well_as_the_region_scope() {
        let commanded = KeyModifiers { command: true, ..KeyModifiers::default() };

        assert_eq!(pressed("e", commanded), running(OperatorId::SEQUENCER_REFRESH_ALL, None));
    }

    #[test]
    fn video_sequence_editor_toggles_snap_and_overlay_frame() {
        let shifted = KeyModifiers { shift: true, ..KeyModifiers::default() };

        assert_eq!(
            pressed("tab", shifted),
            Some(SequencerKeyOperation::Run(PressedOperation::MediaEditor(MediaEditorOperator::ToggleSnapSequencer)))
        );
        assert_eq!(
            pressed("o", shifted),
            Some(SequencerKeyOperation::Run(PressedOperation::MediaEditor(
                MediaEditorOperator::ToggleShowOverlayFrame
            )))
        );
    }

    #[test]
    fn sequencer_and_preview_bind_overlay_marker_and_ghost_border() {
        assert_eq!(
            pressed("o", KeyModifiers::default()),
            Some(SequencerKeyOperation::Run(PressedOperation::MediaEditor(MediaEditorOperator::ResetOverlayFrame)))
        );
        assert_eq!(
            pressed("m", KeyModifiers::default()),
            Some(SequencerKeyOperation::Run(PressedOperation::MediaEditor(MediaEditorOperator::AddMarker)))
        );
        assert_eq!(
            sequencer_key_operation(&[PREVIEW_SCOPE, EDITOR_SCOPE], "o", KeyModifiers::default()),
            Some(SequencerKeyOperation::DrawPreviewBorder)
        );
    }
}
