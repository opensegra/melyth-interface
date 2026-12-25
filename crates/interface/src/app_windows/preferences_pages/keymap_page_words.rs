use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const PRESS_A_KEY: &str = "Press a key…";
pub const HIDE_KEYS_TOOLTIP: &str = "Hide this keymap's keys";
pub const SHOW_KEYS_TOOLTIP: &str = "Show this keymap's keys";
pub const ADD_NEW_TOOLTIP: &str = "Type the id of an operator to give it a key";
pub const EXPORT_TITLE: &str = "Export Keymap";
pub const IMPORT_TITLE: &str = "Import Keymap";
pub const KEYMAP_FILE_NAME: &str = "keymap.json";
pub const KEYMAP_FILE_EXTENSION: &str = "json";
pub const RESET_TO_DEFAULT: &str = "Reset to Default";
pub const REMOVE_KEY: &str = "Remove Key";
pub const MODIFIERS_LABEL: &str = "Modifiers";
pub const DOUBLE_CLICK_VALUE: &str = "Double Click";
pub const PRESS_VALUE: &str = "Press";

pub const KEYMAP_PREFERENCE_ARRIVALS: [(&str, &str); 0] = [];

pub const ITEM_MODIFIERS: [(&str, &str); 4] =
    [("shift", "Shift"), ("control", "Control"), ("option", "Option"), ("command", "Command")];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(rename_all = "snake_case")]
pub struct KeymapArrival {
    pub preference: String,
    pub arrives: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(rename_all = "snake_case")]
pub struct KeymapItemModifier {
    pub id: String,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(rename_all = "snake_case")]
pub struct KeymapPageWords {
    pub press_a_key: String,
    pub hide_keys_tooltip: String,
    pub show_keys_tooltip: String,
    pub add_new_tooltip: String,
    pub export_title: String,
    pub import_title: String,
    pub keymap_file_name: String,
    pub keymap_file_extension: String,
    pub reset_to_default: String,
    pub remove_key: String,
    pub modifiers_label: String,
    pub arrivals: Vec<KeymapArrival>,
    pub item_modifiers: Vec<KeymapItemModifier>,
}

pub fn keymap_page_words() -> KeymapPageWords {
    KeymapPageWords {
        press_a_key: PRESS_A_KEY.to_owned(),
        hide_keys_tooltip: HIDE_KEYS_TOOLTIP.to_owned(),
        show_keys_tooltip: SHOW_KEYS_TOOLTIP.to_owned(),
        add_new_tooltip: ADD_NEW_TOOLTIP.to_owned(),
        export_title: EXPORT_TITLE.to_owned(),
        import_title: IMPORT_TITLE.to_owned(),
        keymap_file_name: KEYMAP_FILE_NAME.to_owned(),
        keymap_file_extension: KEYMAP_FILE_EXTENSION.to_owned(),
        reset_to_default: RESET_TO_DEFAULT.to_owned(),
        remove_key: REMOVE_KEY.to_owned(),
        modifiers_label: MODIFIERS_LABEL.to_owned(),
        arrivals: KEYMAP_PREFERENCE_ARRIVALS
            .iter()
            .map(|(preference, arrives)| KeymapArrival {
                preference: (*preference).to_owned(),
                arrives: (*arrives).to_owned(),
            })
            .collect(),
        item_modifiers: ITEM_MODIFIERS
            .iter()
            .map(|(id, title)| KeymapItemModifier { id: (*id).to_owned(), title: (*title).to_owned() })
            .collect(),
    }
}

pub fn shortcut_kind_label(is_double_tap: bool) -> String {
    format!("Type: Keyboard · Value: {}", if is_double_tap { DOUBLE_CLICK_VALUE } else { PRESS_VALUE })
}

pub fn bound_operation_label(operation: &str) -> String {
    format!("Operator: {operation}")
}

pub fn press_a_key_for(title: &str) -> String {
    format!("Press a key for {title}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_item_menu_says_what_kind_of_key_it_is() {
        assert_eq!(shortcut_kind_label(true), "Type: Keyboard · Value: Double Click");
        assert_eq!(shortcut_kind_label(false), "Type: Keyboard · Value: Press");
    }

    #[test]
    fn no_keymap_preference_waits_on_another_stage() {
        let said = keymap_page_words();
        let waiting: Vec<&str> = said.arrivals.iter().map(|arrival| arrival.preference.as_str()).collect();

        assert!(
            waiting.is_empty(),
            "rmb_action, use_alt_tool and use_alt_cursor are set by ProductionAction::SetKeymapPreferences              and read by KeymapPreferences::active_variants, so the page waits on nothing: {waiting:?}"
        );
        assert_eq!(said.item_modifiers[3].title, "Command");
    }
}
