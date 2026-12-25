use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::{form_of_prefixed_table, form_of_table};
use crate::panels::panel_row::{PanelLayout, RegionLayout};

pub const HAIR_ARRIVES: &str = "#154";

const USD_IMPORT_FORM: &str = include_str!("../../../data/interface/forms/options_usd_import.tsv");
const USD_EXPORT_FORM: &str = include_str!("../../../data/interface/forms/options_usd_export.tsv");

pub fn usd_import_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(USD_IMPORT_FORM, snapshot)
}

pub fn usd_export_panels(snapshot: &AppWindowSnapshot, prefix: &str) -> Vec<PanelLayout> {
    form_of_prefixed_table(USD_EXPORT_FORM, snapshot, prefix).panels.into_vec()
}

pub fn usd_export_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_prefixed_table(USD_EXPORT_FORM, snapshot, "")
}
