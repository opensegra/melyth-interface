use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_actions::keymap::keymap_binding::{KeymapBinding, KeymapPreference};
use melyth_interface_draw::layout_tree::{ChoiceOption, LabelAlignment, LabelTone, PropertyControl};

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::shortcut_edit::ShortcutEdit;
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;

pub const KEYMAP_PRESET_PATH: &str = "KeyMap.preset";
pub const KEYMAP_SETTINGS_OPEN_PATH: &str = "Preferences.keymap.show_ui_keyconfig";
pub const KEYMAP_CHILDREN_PREFIX: &str = "KeyMap.show_expanded_children.";
pub const KEYMAP_ITEMS_PREFIX: &str = "KeyMap.show_expanded_items.";
pub const KEYMAP_ACTIVE_PREFIX: &str = "KeyMap.active.";
pub const KEYMAP_PREFERENCE_PREFIX: &str = "KeyMap.preference.";
pub const KEYMAP_NEW_OPERATION_PREFIX: &str = "KeyMap.new_operation.";

const OPEN_ICON: &str = "DISCLOSURE_TRI_DOWN";
const CLOSED_ICON: &str = "DISCLOSURE_TRI_RIGHT";
const RESTORE_ICON: &str = "BACK";
const REMOVE_ICON: &str = "X";
const REMOVE_ADDED_ICON: &str = "TRACKING_CLEAR_BACKWARDS";
const ADD_ICON: &str = "ADD";
const RESTORE_LABEL: &str = "Restore";
const ADD_LABEL: &str = "Add New";
const SETTINGS_LABEL: &str = "Preferences";
const NEW_OPERATION_TOOLTIP: &str = "Type the id of an operator to give it a key";
const RESTORE_ITEM_TOOLTIP: &str = "Restore Key Map Item";
const REMOVE_ITEM_TOOLTIP: &str = "Remove Key Map Item";
const NOTHING_FOUND: &str = "No key matches the search";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingState {
    Standard,
    Changed,
    Added,
    Removed,
}

#[derive(Clone, Debug, PartialEq)]
pub enum KeymapLine {
    Heading { keymap: String, open: bool, restores: bool },
    OwnKeys { keymap: String, open: bool },
    Binding { binding: KeymapBinding, state: BindingState },
    Pointer { title: String, label: String },
    NewBinding { keymap: String, operator: Option<OperatorId> },
    NothingFound,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeymapContent {
    pub presets: Vec<String>,
    pub settings: Option<Vec<KeymapPreference>>,
    pub settings_open: bool,
    pub lines: Vec<(u8, KeymapLine)>,
}

pub fn keymap_operation(operator: OperatorId, named: &str) -> PressedOperation {
    PressedOperation::Operator { operator, choice: OperatorChoice::of_parts(vec![ChoicePart::Text(named.to_owned())]) }
}

fn label(text: &str) -> PanelRow {
    PanelRow::Label { text: text.to_owned(), icon: None }
}

fn choice_option(identifier: &str, title: &str) -> ChoiceOption {
    ChoiceOption {
        identifier: identifier.to_owned(),
        label: title.to_owned(),
        icon: None,
        tooltip: None,
        arrives: None,
    }
}

fn property(path: String, label: &str, control: PropertyControl, icon: Option<&str>) -> PanelRow {
    PanelRow::Property {
        field: PanelField::of(path),
        label: label.to_owned(),
        control,
        icon: icon.map(str::to_owned),
        enabled: true,
    }
}

fn disclosure(path: String, open: bool) -> PanelRow {
    let icon = if open { OPEN_ICON } else { CLOSED_ICON };

    PanelRow::Presented {
        look: RowLook { flat: Some(true), ..RowLook::default() },
        children: vec![property(path, "", PropertyControl::Toggle, Some(icon))],
    }
}

fn with_tooltip(text: &str, row: PanelRow) -> PanelRow {
    PanelRow::Tooltip { text: text.to_owned(), children: vec![row] }
}

fn icon_button(operation: PressedOperation, icon: &str) -> PanelRow {
    PanelRow::Operator { operation, label: String::new(), icon: Some(icon.to_owned()), enabled: true }
}

fn heading_row(keymap: &str, open: bool, restores: bool) -> PanelRow {
    let mut children = vec![disclosure(format!("{KEYMAP_CHILDREN_PREFIX}{keymap}"), open), label(keymap)];

    if restores {
        children.push(PanelRow::Operator {
            operation: keymap_operation(OperatorId::PREFERENCES_KEYMAP_RESTORE, keymap),
            label: RESTORE_LABEL.to_owned(),
            icon: None,
            enabled: true,
        });
    }

    PanelRow::Row { children, aligned: true }
}

fn binding_row(binding: &KeymapBinding, state: BindingState) -> PanelRow {
    let identity = binding.identity();
    let (operator, icon, tooltip) = match state {
        BindingState::Standard => (OperatorId::PREFERENCES_KEYITEM_REMOVE, REMOVE_ICON, REMOVE_ITEM_TOOLTIP),
        BindingState::Added => (OperatorId::PREFERENCES_KEYITEM_REMOVE, REMOVE_ADDED_ICON, REMOVE_ITEM_TOOLTIP),
        BindingState::Changed | BindingState::Removed => {
            (OperatorId::PREFERENCES_KEYITEM_RESTORE, RESTORE_ICON, RESTORE_ITEM_TOOLTIP)
        }
    };
    let key = PanelRow::Operator {
        operation: PressedOperation::Shortcut(ShortcutEdit::Change { binding: binding.clone() }),
        label: binding.shortcut.label(),
        icon: None,
        enabled: state != BindingState::Removed,
    };

    PanelRow::Row {
        children: vec![
            property(format!("{KEYMAP_ACTIVE_PREFIX}{identity}"), &binding.title, PropertyControl::Toggle, None),
            with_tooltip(&binding.operation, key),
            with_tooltip(tooltip, icon_button(keymap_operation(operator, &identity), icon)),
        ],
        aligned: false,
    }
}

fn new_binding_row(keymap: &str, operator: Option<OperatorId>) -> PanelRow {
    let operation = match operator {
        Some(operator) => PressedOperation::Shortcut(ShortcutEdit::Assign { operator, keymap: keymap.to_owned() }),
        None => keymap_operation(OperatorId::PREFERENCES_KEYITEM_ADD, keymap),
    };
    let named = property(format!("{KEYMAP_NEW_OPERATION_PREFIX}{keymap}"), "", PropertyControl::Text, None);

    PanelRow::Row {
        children: vec![
            with_tooltip(NEW_OPERATION_TOOLTIP, named),
            PanelRow::Operator {
                operation,
                label: ADD_LABEL.to_owned(),
                icon: Some(ADD_ICON.to_owned()),
                enabled: operator.is_some(),
            },
        ],
        aligned: false,
    }
}

fn line_row(line: &KeymapLine) -> PanelRow {
    match line {
        KeymapLine::Heading { keymap, open, restores } => heading_row(keymap, *open, *restores),
        KeymapLine::OwnKeys { keymap, open } => PanelRow::Row {
            children: vec![
                disclosure(format!("{KEYMAP_ITEMS_PREFIX}{keymap}"), *open),
                label(&format!("{keymap} (Global)")),
            ],
            aligned: true,
        },
        KeymapLine::Binding { binding, state } => binding_row(binding, *state),
        KeymapLine::Pointer { title, label: keys } => PanelRow::Row {
            children: vec![
                label(title),
                PanelRow::StyledLabel {
                    text: keys.clone(),
                    icon: None,
                    alignment: LabelAlignment::Right,
                    tone: LabelTone::Dimmed,
                },
            ],
            aligned: false,
        },
        KeymapLine::NewBinding { keymap, operator } => new_binding_row(keymap, *operator),
        KeymapLine::NothingFound => label(NOTHING_FOUND),
    }
}

pub fn keymap_line_rows(content: Option<&KeymapContent>) -> Vec<PanelRow> {
    let lines = content.map(|content| content.lines.as_slice()).unwrap_or_default();

    lines
        .iter()
        .map(|(levels, line)| match levels {
            0 => line_row(line),
            _ => PanelRow::Indented { levels: *levels, children: vec![line_row(line)] },
        })
        .collect()
}

pub fn keymap_preset_rows(content: Option<&KeymapContent>) -> Vec<PanelRow> {
    let Some(content) = content else { return Vec::new() };
    let options = content.presets.iter().map(|name| choice_option(name, name)).collect();

    vec![property(KEYMAP_PRESET_PATH.to_owned(), "", PropertyControl::Choice { options, expanded: false }, None)]
}

fn setting_row(preference: &KeymapPreference) -> PanelRow {
    let control = if preference.is_toggle() {
        PropertyControl::Toggle
    } else {
        let options = preference.choices.iter().map(|choice| choice_option(&choice.id, &choice.title)).collect();

        PropertyControl::Choice { options, expanded: true }
    };
    let path = format!("{KEYMAP_PREFERENCE_PREFIX}{}", preference.id);

    with_tooltip(&preference.description, property(path, &preference.label, control, None))
}

pub fn keymap_setting_rows(content: Option<&KeymapContent>) -> Vec<PanelRow> {
    let Some((content, settings)) = content.and_then(|content| Some((content, content.settings.as_ref()?))) else {
        return Vec::new();
    };
    let heading = PanelRow::Row {
        children: vec![disclosure(KEYMAP_SETTINGS_OPEN_PATH.to_owned(), content.settings_open), label(SETTINGS_LABEL)],
        aligned: true,
    };
    let shown = settings.iter().filter(|_| content.settings_open).map(setting_row);

    vec![PanelRow::Boxed { children: std::iter::once(heading).chain(shown).collect() }]
}

#[cfg(test)]
mod tests {
    use melyth_actions::keymap::shortcut::{ModifierFlags, Shortcut};

    use super::*;

    fn saving() -> KeymapBinding {
        let operation = OperatorId::WM_SAVE_MAINFILE.idname();

        KeymapBinding::new("Window", operation, operation, "Save", Shortcut::pressed("s", ModifierFlags::COMMAND))
    }

    fn operations_in(row: &PanelRow, found: &mut Vec<(PressedOperation, bool)>) {
        if let PanelRow::Operator { operation, enabled, .. } = row {
            found.push((operation.clone(), *enabled));
        }

        for child in row.child_rows() {
            operations_in(child, found);
        }
    }

    fn operations_of(line: KeymapLine) -> Vec<(PressedOperation, bool)> {
        let content = KeymapContent { lines: vec![(2, line)], ..KeymapContent::default() };
        let mut found = Vec::new();

        for row in keymap_line_rows(Some(&content)) {
            operations_in(&row, &mut found);
        }

        found
    }

    #[test]
    fn a_standard_key_is_changed_or_removed_and_a_removed_one_only_restored() {
        let binding = saving();
        let change = PressedOperation::Shortcut(ShortcutEdit::Change { binding: binding.clone() });
        let named = |operator| keymap_operation(operator, &binding.identity());
        let line = |state| KeymapLine::Binding { binding: binding.clone(), state };

        assert_eq!(
            operations_of(line(BindingState::Standard)),
            [(change.clone(), true), (named(OperatorId::PREFERENCES_KEYITEM_REMOVE), true)]
        );
        assert_eq!(
            operations_of(line(BindingState::Removed)),
            [(change, false), (named(OperatorId::PREFERENCES_KEYITEM_RESTORE), true)]
        );
    }

    #[test]
    fn a_new_key_waits_for_the_name_of_an_operator() {
        let line = |operator| KeymapLine::NewBinding { keymap: "Window".to_owned(), operator };
        let enabled = |operator| operations_of(line(operator)).iter().map(|(_, enabled)| *enabled).collect::<Vec<_>>();

        assert_eq!(enabled(None), [false]);
        assert_eq!(enabled(Some(OperatorId::OBJECT_DELETE)), [true]);
    }

    #[test]
    fn the_keymap_s_settings_open_and_close() {
        let preference = KeymapPreference {
            id: "use_v3d_tab_menu".to_owned(),
            label: "Tab for Pie Menu".to_owned(),
            standard: "false".to_owned(),
            choices: Vec::new(),
            description: String::new(),
        };
        let rows_of = |settings_open| {
            let settings = Some(vec![preference.clone()]);
            let content = KeymapContent { settings, settings_open, ..KeymapContent::default() };

            keymap_setting_rows(Some(&content)).iter().map(|row| row.child_rows().len()).collect::<Vec<_>>()
        };

        assert_eq!(rows_of(false), [1]);
        assert_eq!(rows_of(true), [2]);
        assert!(keymap_setting_rows(Some(&KeymapContent::default())).is_empty());
    }
}
