use std::collections::HashMap;

use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_screen_values::main_menu_bar::APPLICATION_MENU_TITLE;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::header_bars::{BarDataBlock, BarField, BarOperation, BarValues, header_menus_bar};
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::row_look::RowLook;
use crate::top_bar::top_bar_operators::{APPLICATION_MENU, APPLICATION_MENU_ICON, BACK_TO_PREVIOUS_ICON};

pub const TOP_BAR_SPACE: &str = "topbar";
pub const TOP_BAR_EDITOR_MENUS: &str = "TOPBAR_MT_editor_menus";
pub const TOP_BAR_HEADER_REGION: &str = "header";
const LEFT_ALIGNMENT: &str = "LEFT";
const BACK_TO_PREVIOUS_TOOLTIP: &str = "Revert back to the original screen layout, before fullscreen area overlay";

pub fn recorded_top_bar_menus() -> Vec<String> {
    header_menus_bar(TOP_BAR_SPACE, TOP_BAR_EDITOR_MENUS).map(|bar| menus_of(&bar.body)).unwrap_or_default()
}

fn menus_of(rows: &[PanelRow]) -> Vec<String> {
    let mut menus: Vec<String> = Vec::new();

    for row in rows {
        let found = match row {
            PanelRow::Operator { operation: PressedOperation::Menu { menu }, .. } => vec![menu.clone()],
            other => menus_of(other.child_rows()),
        };

        for menu in found {
            if !menus.contains(&menu) {
                menus.push(menu);
            }
        }
    }

    menus
}

fn menu_binding(menu: &str, shows_menus: bool) -> BarOperation {
    let (label, icon) = match (menu == APPLICATION_MENU, shows_menus) {
        (true, true) => (Some(String::new()), Some(APPLICATION_MENU_ICON.to_owned())),
        (true, false) => (Some(APPLICATION_MENU_TITLE.to_owned()), None),
        (false, _) => (None, None),
    };

    BarOperation::Pressed {
        operation: PressedOperation::Menu { menu: menu.to_owned() },
        icon,
        tooltip: String::new(),
        look: Some(RowLook::PLAIN.menu()),
        label,
        enabled: true,
    }
}

fn header_operations(shows_menus: bool) -> HashMap<String, BarOperation> {
    let back = PressedOperation::of_operator(OperatorId::SCREEN_BACK_TO_PREVIOUS);
    let back_binding = BarOperation::Pressed {
        operation: back.clone(),
        icon: Some(BACK_TO_PREVIOUS_ICON.to_owned()),
        tooltip: BACK_TO_PREVIOUS_TOOLTIP.to_owned(),
        look: None,
        label: None,
        enabled: true,
    };
    let mut operations: HashMap<String, BarOperation> = recorded_top_bar_menus()
        .iter()
        .map(|menu| {
            let binding = menu_binding(menu, shows_menus);

            (PressedOperation::Menu { menu: menu.clone() }.control_id(), binding)
        })
        .collect();

    operations.insert(back.control_id(), back_binding);

    operations
}

pub struct TopBarHeaderValues {
    read: HashMap<String, ShownValue>,
    operations: HashMap<String, BarOperation>,
    states: PanelStateContext,
    fields: HashMap<String, BarField>,
    data_blocks: HashMap<String, BarDataBlock>,
}

impl TopBarHeaderValues {
    pub fn left_side(shows_menus: bool, area_maximized: bool) -> Self {
        let read = HashMap::from([
            ("Region.alignment".to_owned(), ShownValue::Choice(LEFT_ALIGNMENT.to_owned())),
            ("Area.show_menus".to_owned(), ShownValue::Flag(shows_menus)),
            ("Screen.show_fullscreen".to_owned(), ShownValue::Flag(area_maximized)),
        ]);

        Self {
            read,
            operations: header_operations(shows_menus),
            states: PanelStateContext::default(),
            fields: HashMap::new(),
            data_blocks: HashMap::new(),
        }
    }

    pub fn bar_values(&self) -> BarValues<'_> {
        BarValues {
            editor_icon: "",
            read: &self.read,
            states: &self.states,
            fields: &self.fields,
            operations: &self.operations,
            data_blocks: &self.data_blocks,
        }
    }
}

pub fn pressed_of(row: &PanelRow) -> Option<(&PressedOperation, &str, bool)> {
    match row {
        PanelRow::Operator { operation, label, icon, .. } => Some((operation, label.as_str(), icon.is_some())),
        other => other.child_rows().iter().find_map(pressed_of),
    }
}

#[cfg(test)]
#[path = "top_bar_header_rows_tests.rs"]
mod top_bar_header_rows_tests;
