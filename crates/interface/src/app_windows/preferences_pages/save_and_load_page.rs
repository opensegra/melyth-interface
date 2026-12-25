use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const SAVE_PROMPT_PATH: &str = "save_and_load.save_prompt";
pub const SAVE_MODIFIED_IMAGES_PATH: &str = "save_and_load.save_modified_images";
pub const SAVE_VERSIONS_PATH: &str = "save_and_load.save_versions";
pub const RECENT_FILES_PATH: &str = "save_and_load.recent_files";
pub const AUTO_SAVES_PATH: &str = "save_and_load.auto_saves";
pub const AUTO_SAVE_MINUTES_PATH: &str = "save_and_load.timer_minutes";
pub const FILE_PREVIEW_PATH: &str = "save_and_load.file_preview_type";
pub const RELATIVE_PATHS_PATH: &str = "save_and_load.relative_paths";
pub const COMPRESS_FILE_PATH: &str = "save_and_load.compress_file";
pub const LOAD_UI_PATH: &str = "save_and_load.load_ui";
pub const FILTERS_FILES_PATH: &str = "save_and_load.filter_files";
pub const SHOWS_HIDDEN_PATH: &str = "save_and_load.show_hidden_files";
pub const AUTO_RUN_SCRIPTS_PATH: &str = "save_and_load.auto_run_scripts";
pub const EXCLUDED_AUTO_RUN_PATHS_LIST: &str = "save_and_load.excluded_auto_run_paths";
pub const EXCLUDED_PATH_PREFIX: &str = "save_and_load.excluded_auto_run_path.";
pub const EXCLUDED_GLOB_PREFIX: &str = "save_and_load.excluded_auto_run_glob.";
pub const EXCLUDED_PATH_ADD_OPERATOR: &str = "save_and_load.excluded_auto_run_path_add";
pub const EXCLUDED_PATH_REMOVE_OPERATOR_PREFIX: &str = "save_and_load.excluded_auto_run_path_remove.";

const SAVE_AND_LOAD_FORM: &str = include_str!("../../../data/interface/forms/preferences_save_and_load.tsv");

pub fn save_and_load_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(SAVE_AND_LOAD_FORM, snapshot)
}
