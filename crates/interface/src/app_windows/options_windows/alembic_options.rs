use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::{form_of_prefixed_table, form_of_table};
use crate::panels::panel_row::{PanelLayout, RegionLayout};

pub const HAIR_ARRIVES: &str = "#154";

const ALEMBIC_IMPORT_FORM: &str = include_str!("../../../data/interface/forms/options_alembic_import.tsv");
const ALEMBIC_EXPORT_FORM: &str = include_str!("../../../data/interface/forms/options_alembic_export.tsv");

pub fn alembic_import_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(ALEMBIC_IMPORT_FORM, snapshot)
}

pub fn alembic_export_panels(snapshot: &AppWindowSnapshot, prefix: &str) -> Vec<PanelLayout> {
    form_of_prefixed_table(ALEMBIC_EXPORT_FORM, snapshot, prefix).panels.into_vec()
}

pub fn alembic_export_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_prefixed_table(ALEMBIC_EXPORT_FORM, snapshot, "")
}
