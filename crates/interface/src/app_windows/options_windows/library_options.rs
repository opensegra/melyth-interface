use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

const LINK_FORM: &str = include_str!("../../../data/interface/forms/options_link_library.tsv");
const APPEND_FORM: &str = include_str!("../../../data/interface/forms/options_append_library.tsv");

pub fn link_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(LINK_FORM, snapshot)
}

pub fn append_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(APPEND_FORM, snapshot)
}
