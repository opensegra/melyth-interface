use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const SHOW_MELYTH_TOOLS_PATH: &str = "general.show_melyth_tools";
pub const CONTROL_ENABLED_PATH: &str = "general.control_enabled";
pub const CLIENTS_EDIT_PATH: &str = "general.clients_edit";
pub const CLIENTS_RENDER_PATH: &str = "general.clients_render";
pub const CLIENTS_FILES_PATH: &str = "general.clients_files";
pub const COMMANDS_PER_MINUTE_PATH: &str = "general.commands_per_minute";
pub const RENDER_MINUTES_PATH: &str = "general.render_minutes";
pub const CLIENTS_CONNECTED_TEXT: &str = "general.clients_connected";
pub const SOCKET_TEXT: &str = "general.socket";
pub const TOKEN_NOTE_TEXT: &str = "general.token_note";

const GENERAL_FORM: &str = include_str!("../../../data/interface/forms/preferences_general.tsv");

pub fn general_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(GENERAL_FORM, snapshot)
}
