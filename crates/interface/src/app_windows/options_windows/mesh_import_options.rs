use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

const OBJ_IMPORT_FORM: &str = include_str!("../../../data/interface/forms/options_obj_import.tsv");
const STL_IMPORT_FORM: &str = include_str!("../../../data/interface/forms/options_stl_import.tsv");
const PLY_IMPORT_FORM: &str = include_str!("../../../data/interface/forms/options_ply_import.tsv");

pub fn obj_import_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(OBJ_IMPORT_FORM, snapshot)
}

pub fn stl_import_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(STL_IMPORT_FORM, snapshot)
}

pub fn ply_import_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(PLY_IMPORT_FORM, snapshot)
}
