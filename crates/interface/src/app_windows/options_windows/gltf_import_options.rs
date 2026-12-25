use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const ROUND_TRIP: &str = "ROUND_TRIP";

const GLTF_IMPORT_FORM: &str = include_str!("../../../data/interface/forms/options_gltf_import.tsv");

pub fn gltf_import_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(GLTF_IMPORT_FORM, snapshot)
}
