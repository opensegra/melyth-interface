use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::{form_of_prefixed_table, form_of_table};
use crate::panels::panel_row::{PanelLayout, RegionLayout};

const FBX_IMPORT_FORM: &str = include_str!("../../../data/interface/forms/options_fbx_import.tsv");
const FBX_LEGACY_IMPORT_FORM: &str = include_str!("../../../data/interface/forms/options_fbx_legacy_import.tsv");
const FBX_EXPORT_FORM: &str = include_str!("../../../data/interface/forms/options_fbx_export.tsv");

pub fn fbx_import_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(FBX_IMPORT_FORM, snapshot)
}

pub fn fbx_legacy_import_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(FBX_LEGACY_IMPORT_FORM, snapshot)
}

pub fn fbx_export_panels(snapshot: &AppWindowSnapshot, prefix: &str) -> Vec<PanelLayout> {
    form_of_prefixed_table(FBX_EXPORT_FORM, snapshot, prefix).panels.into_vec()
}

pub fn fbx_export_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_prefixed_table(FBX_EXPORT_FORM, snapshot, "")
}
