use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::form_table::form_of_table;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelLayout;
use crate::panels::row_look::RowLook;

pub const OBJECT_TRANSFORM_FORM: &str = include_str!("../../data/interface/forms/chrome_object_transform.tsv");
pub const BUTTONS_FORM: &str = include_str!("../../data/interface/forms/chrome_buttons.tsv");
pub const SLOT_LISTS_FORM: &str = include_str!("../../data/interface/forms/chrome_slot_lists.tsv");
pub const SIDEBAR_PANELS_FORM: &str = include_str!("../../data/interface/forms/chrome_sidebar_panels.tsv");
pub const HEADER_READOUT_FORM: &str = include_str!("../../data/interface/forms/chrome_header_readout.tsv");

pub fn form_panel(table: &str, panel_id: &str, values: &AppWindowSnapshot) -> Option<PanelLayout> {
    form_of_table(table, values).panels.by_name(panel_id).cloned()
}

pub fn titled_form_panel(
    table: &str,
    panel_id: &str,
    values: &AppWindowSnapshot,
    id: &str,
    title: &str,
) -> PanelLayout {
    let layout = form_panel(table, panel_id, values);

    PanelLayout {
        id: id.to_owned(),
        title: title.to_owned(),
        closed: false,
        hides_header: false,
        header: Vec::new(),
        body: layout.map(|panel| panel.body).unwrap_or_default(),
        children: Vec::new(),
    }
}

pub fn with_flag(values: AppWindowSnapshot, key: &str, flag: bool) -> AppWindowSnapshot {
    values.with_value(key, ShownValue::Flag(flag))
}

pub fn listed_entry(id: impl Into<String>, label: impl Into<String>, detail: impl Into<String>) -> ListedEntry {
    ListedEntry { id: id.into(), label: label.into(), detail: detail.into(), enabled: true, picture: 0 }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChromeButton {
    pub operation: PressedOperation,
    pub label: String,
    pub icon: Option<String>,
    pub tooltip: String,
    pub look: Option<RowLook>,
    pub enabled: bool,
}

impl ChromeButton {
    pub fn new(operation: PressedOperation, label: &str, icon: Option<&str>) -> ChromeButton {
        ChromeButton {
            operation,
            label: label.to_owned(),
            icon: icon.map(str::to_owned),
            tooltip: String::new(),
            look: None,
            enabled: true,
        }
    }

    pub fn told(self, tooltip: &str) -> ChromeButton {
        ChromeButton { tooltip: tooltip.to_owned(), ..self }
    }

    pub fn looking(self, look: RowLook) -> ChromeButton {
        ChromeButton { look: Some(look), ..self }
    }

    pub fn enabled_when(self, enabled: bool) -> ChromeButton {
        ChromeButton { enabled, ..self }
    }
}

pub fn buttons_panel(buttons: &[ChromeButton]) -> PanelLayout {
    let mut values = AppWindowSnapshot::default();
    let mut entries = Vec::new();

    for (index, button) in buttons.iter().enumerate() {
        values = with_flag(values, &format!("button.disabled:{index}"), !button.enabled);
        values = with_flag(values, &format!("button.presented:{index}"), button.look.is_some());
        values = values
            .with_text(&format!("button.tip:{index}"), &button.tooltip)
            .with_operation(&format!("button.press:{index}"), button.operation.clone());
        if let Some(look) = button.look {
            values = values.with_look(&format!("button.look:{index}"), look);
        }

        entries.push(listed_entry(index.to_string(), button.label.clone(), button.icon.clone().unwrap_or_default()));
    }

    titled_form_panel(BUTTONS_FORM, "buttons", &values.with_list("buttons", entries), "buttons", "")
}

#[cfg(test)]
#[path = "chrome_forms_tests.rs"]
mod chrome_forms_tests;
