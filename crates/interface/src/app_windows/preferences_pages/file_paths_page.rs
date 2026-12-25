use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const FONTS_PATH: &str = "file_paths.fonts";
pub const ANIMATION_PLAYER_PRESET_PATH: &str = "file_paths.animation_player_preset";
pub const SHOWS_CUSTOM_PLAYER_PATH: &str = "file_paths.shows_custom_animation_player";
pub const ANIMATION_PLAYER_PATH: &str = "file_paths.animation_player";
pub const CHOOSE_OPERATOR_PREFIX: &str = "file_paths.choose.";
pub const SCRIPT_DIRECTORIES_LIST: &str = "file_paths.script_directories";
pub const SCRIPT_DIRECTORY_NAME_PREFIX: &str = "file_paths.script_directory_name.";
pub const SCRIPT_DIRECTORY_PATH_PREFIX: &str = "file_paths.script_directory_path.";
pub const SCRIPT_DIRECTORY_ADD_OPERATOR: &str = "file_paths.script_directory_add";
pub const SCRIPT_DIRECTORY_REMOVE_OPERATOR_PREFIX: &str = "file_paths.script_directory_remove.";
pub const ADD_ICON: &str = "ADD";
pub const ALERT_ICON: &str = "ERROR";

const FILE_PATHS_FORM: &str = include_str!("../../../data/interface/forms/preferences_file_paths.tsv");

pub fn file_paths_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(FILE_PATHS_FORM, snapshot)
}
