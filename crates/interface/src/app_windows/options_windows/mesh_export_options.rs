use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_prefixed_table;
use crate::panels::panel_row::{PanelLayout, RegionLayout};

const OBJ_EXPORT_FORM: &str = include_str!("../../../data/interface/forms/options_obj_export.tsv");
const STL_EXPORT_FORM: &str = include_str!("../../../data/interface/forms/options_stl_export.tsv");
const PLY_EXPORT_FORM: &str = include_str!("../../../data/interface/forms/options_ply_export.tsv");

pub fn obj_export_panels(snapshot: &AppWindowSnapshot, prefix: &str) -> Vec<PanelLayout> {
    form_of_prefixed_table(OBJ_EXPORT_FORM, snapshot, prefix).panels.into_vec()
}

pub fn stl_export_panels(snapshot: &AppWindowSnapshot, prefix: &str) -> Vec<PanelLayout> {
    form_of_prefixed_table(STL_EXPORT_FORM, snapshot, prefix).panels.into_vec()
}

pub fn ply_export_panels(snapshot: &AppWindowSnapshot, prefix: &str) -> Vec<PanelLayout> {
    form_of_prefixed_table(PLY_EXPORT_FORM, snapshot, prefix).panels.into_vec()
}

pub fn obj_export_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_prefixed_table(OBJ_EXPORT_FORM, snapshot, "")
}

pub fn stl_export_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_prefixed_table(STL_EXPORT_FORM, snapshot, "")
}

pub fn ply_export_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_prefixed_table(PLY_EXPORT_FORM, snapshot, "")
}
