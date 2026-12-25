use melyth_action_values::operator_connection::OperatorId;

pub const BUTTON_CONTEXT_MENU: &str = "WM_MT_button_context";
pub const UNSET_PROPERTY_ROW: &str = OperatorId::UI_UNSET_PROPERTY_BUTTON.idname();
pub const MENU_TITLE: &str = "Property";
pub const COPY_DATA_PATH_ROW: &str = OperatorId::UI_COPY_DATA_PATH_BUTTON.idname();
pub const COPY_FULL_DATA_PATH_ROW: &str = "ui.copy_data_path_button.full_path";

const PATH_SEPARATOR: char = '|';

pub fn popup_id_of(path: &str) -> String {
    format!("{BUTTON_CONTEXT_MENU}{PATH_SEPARATOR}{path}")
}

pub fn unset_operator_id(path: &str) -> String {
    format!("{UNSET_PROPERTY_ROW}{PATH_SEPARATOR}{path}")
}

pub fn copy_data_path_operator_id(path: &str, with_root: bool) -> String {
    let row = if with_root { COPY_FULL_DATA_PATH_ROW } else { COPY_DATA_PATH_ROW };

    format!("{row}{PATH_SEPARATOR}{path}")
}
