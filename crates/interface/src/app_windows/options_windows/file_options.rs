use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

const OPEN_PROJECT_FORM: &str = include_str!("../../../data/interface/forms/options_open_project.tsv");
const FIND_MISSING_FILES_FORM: &str = include_str!("../../../data/interface/forms/options_find_missing_files.tsv");

pub fn open_project_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(OPEN_PROJECT_FORM, snapshot)
}

pub fn find_missing_files_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(FIND_MISSING_FILES_FORM, snapshot)
}
