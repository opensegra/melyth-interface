use crate::app_windows::theme_preset_changes::{
    add_theme_preset, remove_theme_preset, reset_default_theme, save_theme_preset,
};
use melyth_action_values::operator_connection::OperatorId;

const NEW_PRESET_NAME: &str = "Preset";

pub struct InterfaceOperator {
    pub id: OperatorId,
    pub run: fn() -> bool,
}

pub const ROWS: &[InterfaceOperator] = &[
    InterfaceOperator {
        id: OperatorId::WM_INTERFACE_THEME_PRESET_ADD,
        run: || add_theme_preset(NEW_PRESET_NAME).is_ok(),
    },
    InterfaceOperator { id: OperatorId::WM_INTERFACE_THEME_PRESET_REMOVE, run: || remove_theme_preset("").is_ok() },
    InterfaceOperator {
        id: OperatorId::WM_INTERFACE_THEME_PRESET_SAVE,
        run: || save_theme_preset(NEW_PRESET_NAME).is_ok(),
    },
    InterfaceOperator { id: OperatorId::PREFERENCES_RESET_DEFAULT_THEME, run: || reset_default_theme().is_ok() },
];

pub fn interface_operator_of(id: OperatorId) -> Option<&'static InterfaceOperator> {
    ROWS_BY_ID.get(&id).copied()
}

static ROWS_BY_ID: std::sync::LazyLock<std::collections::HashMap<OperatorId, &'static InterfaceOperator>> =
    std::sync::LazyLock::new(|| ROWS.iter().map(|row| (row.id, row)).collect());
