use std::collections::HashMap;

use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::header_strip::arrives_tooltip;
use crate::panels::header_bars::{BarOperation, BarValues, header_bar_rows};
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use crate::preferences_editor::preferences_values::preference_value;

pub const AUTO_SAVE_PATH: &str = "Preferences.use_preferences_save";
pub const DIRTY_PATH: &str = "Preferences.is_dirty";

const PREFERENCES_SPACE: &str = "preferences";
const HEADER_REGION: &str = "header";
const EDITOR_ICON: &str = "PREFERENCES";
const SHOW_MENUS_PATH: &str = "Area.show_menus";
const SKIP_SAVE_ON_EXIT_PATH: &str = "app.use_userpref_skip_save_on_exit";
const SAVE_LABEL: &str = "Save Preferences";
const DIRTY_MARK: &str = "* ";
pub const SAVE_ARRIVES: &str = "#2300";

fn flag_of(path: &str, values: &HashMap<String, ShownValue>) -> bool {
    matches!(preference_value(path, values), ShownValue::Flag(true))
}

fn recorded_save_operation() -> PressedOperation {
    PressedOperation::of_operator(OperatorId::WM_SAVE_USERPREF)
}

pub fn save_operation() -> PressedOperation {
    PressedOperation::Arriving { issue: SAVE_ARRIVES.to_owned(), label: SAVE_LABEL.to_owned() }
}

fn read_values(values: &HashMap<String, ShownValue>, shows_menus: bool) -> HashMap<String, ShownValue> {
    HashMap::from([
        (SHOW_MENUS_PATH.to_owned(), ShownValue::Flag(shows_menus)),
        (AUTO_SAVE_PATH.to_owned(), ShownValue::Flag(flag_of(AUTO_SAVE_PATH, values))),
        (SKIP_SAVE_ON_EXIT_PATH.to_owned(), ShownValue::Flag(false)),
    ])
}

fn bar_operations(dirty: bool) -> HashMap<String, BarOperation> {
    let label = if dirty { format!("{DIRTY_MARK}{SAVE_LABEL}") } else { SAVE_LABEL.to_owned() };
    let save = BarOperation::Pressed {
        operation: save_operation(),
        label: Some(label),
        icon: None,
        tooltip: arrives_tooltip(SAVE_LABEL, SAVE_ARRIVES),
        look: None,
        enabled: false,
    };

    HashMap::from([(recorded_save_operation().control_id(), save)])
}

pub fn preferences_header_rows(values: &HashMap<String, ShownValue>, shows_menus: bool) -> Vec<PanelRow> {
    let read = read_values(values, shows_menus);
    let operations = bar_operations(flag_of(DIRTY_PATH, values));
    let fields = HashMap::new();
    let data_blocks = HashMap::new();
    let states = PanelStateContext::default();
    let bar = BarValues {
        editor_icon: EDITOR_ICON,
        read: &read,
        states: &states,
        fields: &fields,
        operations: &operations,
        data_blocks: &data_blocks,
    };

    header_bar_rows(PREFERENCES_SPACE, HEADER_REGION, &bar)
}

#[cfg(test)]
#[path = "preferences_header_tests.rs"]
mod preferences_header_tests;
