use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::app_windows::options_windows::alembic_options::alembic_export_panels;
use crate::app_windows::options_windows::fbx_options::fbx_export_panels;
use crate::app_windows::options_windows::gltf_export_options::gltf_export_panels;
use crate::app_windows::options_windows::mesh_export_options::{
    obj_export_panels, ply_export_panels, stl_export_panels,
};
use crate::app_windows::options_windows::usd_options::usd_export_panels;
use crate::panels::panel_row::{PanelLayout, RegionLayout};
use crate::view_state::file_format_settings::EXPORTER_SETTING_PREFIX;

pub const EXPORTER_KIND_TEXT: &str = "exporter.kind";
pub const ACTIVE_EXPORTER_PANEL: &str = "exporters.active_exporter";

const COLLECTION_EXPORTERS_FORM: &str = include_str!("../../../data/interface/forms/options_collection_exporters.tsv");

fn active_exporter_panels(snapshot: &AppWindowSnapshot) -> Vec<PanelLayout> {
    match snapshot.text(EXPORTER_KIND_TEXT) {
        "obj" => obj_export_panels(snapshot, EXPORTER_SETTING_PREFIX),
        "stl" => stl_export_panels(snapshot, EXPORTER_SETTING_PREFIX),
        "ply" => ply_export_panels(snapshot, EXPORTER_SETTING_PREFIX),
        "fbx" => fbx_export_panels(snapshot, EXPORTER_SETTING_PREFIX),
        "gltf" => gltf_export_panels(snapshot, EXPORTER_SETTING_PREFIX),
        "usd" => usd_export_panels(snapshot, EXPORTER_SETTING_PREFIX),
        "alembic" => alembic_export_panels(snapshot, EXPORTER_SETTING_PREFIX),
        _ => Vec::new(),
    }
}

pub fn collection_exporters_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    let mut layout = form_of_table(COLLECTION_EXPORTERS_FORM, snapshot);

    if let Some(active) = layout.panels.by_name_mut(ACTIVE_EXPORTER_PANEL) {
        active.children = active_exporter_panels(snapshot);
    }

    layout
}
