use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const MATERIAL_LINK_PATH: &str = "editing.material_link";
pub const ALIGN_TO_PATH: &str = "editing.align_to";
pub const ENTER_EDIT_MODE_PATH: &str = "editing.enter_edit_mode";
pub const DUPLICATE_PATH_PREFIX: &str = "editing.duplicate.";
pub const SURFACE_PROJECT_PATH: &str = "editing.surface_project";
pub const LOCK_ADJUST_PATH: &str = "editing.lock_adjust";

pub fn duplicate_path(kind: &str) -> String {
    format!("{DUPLICATE_PATH_PREFIX}{kind}")
}

const EDITING_FORM: &str = include_str!("../../../data/interface/forms/preferences_editing.tsv");

pub fn editing_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(EDITING_FORM, snapshot)
}
