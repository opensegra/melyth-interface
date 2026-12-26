use crate::app_windows::theme_preset_changes::{
    add_theme_preset, remove_theme_preset, reset_default_theme, save_theme_preset,
};
use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::interface_theme::theme_store::read_theme_store;

const NEW_PRESET_NAME: &str = "Preset";
const ACTIVE_PRESET: &str = "";

fn unused_preset_name(taken: &[String]) -> String {
    let mut name = NEW_PRESET_NAME.to_owned();
    let mut number = 2;

    while taken.contains(&name) {
        name = format!("{NEW_PRESET_NAME} {number}");
        number += 1;
    }

    name
}

fn added_theme_preset() -> bool {
    read_theme_store(|store, _| store.preset_names())
        .is_ok_and(|taken| add_theme_preset(&unused_preset_name(&taken)).is_ok())
}

pub struct InterfaceOperator {
    pub id: OperatorId,
    pub run: fn() -> bool,
}

pub const ROWS: &[InterfaceOperator] = &[
    InterfaceOperator { id: OperatorId::WM_INTERFACE_THEME_PRESET_ADD, run: added_theme_preset },
    InterfaceOperator {
        id: OperatorId::WM_INTERFACE_THEME_PRESET_REMOVE,
        run: || remove_theme_preset(ACTIVE_PRESET).is_ok(),
    },
    InterfaceOperator {
        id: OperatorId::WM_INTERFACE_THEME_PRESET_SAVE,
        run: || save_theme_preset(ACTIVE_PRESET).is_ok(),
    },
    InterfaceOperator { id: OperatorId::PREFERENCES_RESET_DEFAULT_THEME, run: || reset_default_theme().is_ok() },
];

pub fn interface_operator_of(id: OperatorId) -> Option<&'static InterfaceOperator> {
    ROWS_BY_ID.get(&id).copied()
}

static ROWS_BY_ID: std::sync::LazyLock<std::collections::HashMap<OperatorId, &'static InterfaceOperator>> =
    std::sync::LazyLock::new(|| ROWS.iter().map(|row| (row.id, row)).collect());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_preset_takes_the_first_unused_name() {
        assert_eq!(unused_preset_name(&[]), "Preset");
        assert_eq!(unused_preset_name(&["Preset".to_owned(), "Preset 2".to_owned()]), "Preset 3");
    }
}
