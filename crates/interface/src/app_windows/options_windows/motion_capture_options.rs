use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

const IMPORT_FORM: &str = include_str!("../../../data/interface/forms/options_motion_capture_import.tsv");
const EXPORT_FORM: &str = include_str!("../../../data/interface/forms/options_motion_capture_export.tsv");

pub fn motion_capture_import_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(IMPORT_FORM, snapshot)
}

pub fn motion_capture_export_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(EXPORT_FORM, snapshot)
}
