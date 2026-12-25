use crate::image_editor::image_editor_controls::{MESH_SELECT_MODE_PREFIX, SYNC_SELECT, UV_MAP, UV_SELECT_MODE};

use super::*;

fn drawn_ids(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Operator { operation, .. } => vec![operation.control_id()],
            PanelRow::Property { field, .. } => vec![field.path().to_owned()],
            other => drawn_ids(other.child_rows()),
        })
        .collect()
}

fn ids_of(snapshot: &ImageEditorSnapshot) -> Vec<String> {
    let settings = ImageAreaSettings::default();
    let inputs = HeaderInputs { snapshot, settings: &settings };
    let (rows, _shown) = header_rows(&inputs, 20.0);

    drawn_ids(&rows)
}

fn in_order(ids: &[String], wanted: &[&str]) -> bool {
    let positions: Vec<Option<usize>> = wanted.iter().map(|id| ids.iter().position(|drawn| drawn == id)).collect();

    positions.iter().all(Option::is_some) && positions.windows(2).all(|pair| pair[0] < pair[1])
}

#[test]
fn the_image_header_draws_its_recorded_rows_in_the_reference_s_order() {
    let ids = ids_of(&ImageEditorSnapshot::default());

    assert!(in_order(&ids, &["menu.editor_type", MODE_MENU, IMAGE_BROWSE, PIN, SHOW_GIZMO, SHOW_OVERLAYS]), "{ids:?}");
    assert!(!ids.iter().any(|id| id == SYNC_SELECT), "{ids:?}");
}

#[test]
fn the_uv_header_draws_three_uv_select_modes_then_the_uv_map_last() {
    let snapshot = ImageEditorSnapshot { is_uv_editor: true, in_edit_mode: true, ..ImageEditorSnapshot::default() };
    let ids = ids_of(&snapshot);

    assert!(!ids.iter().any(|id| id == MODE_MENU), "{ids:?}");
    assert_eq!(ids.iter().filter(|id| id.as_str() == UV_SELECT_MODE).count(), 3, "{ids:?}");
    assert!(
        in_order(&ids, &["menu.editor_type", SYNC_SELECT, UV_SELECT_MODE, IMAGE_BROWSE, SHOW_OVERLAYS, UV_MAP]),
        "{ids:?}"
    );
}

#[test]
fn uv_sync_selection_draws_the_mesh_select_modes_from_the_one_template() {
    let mut snapshot = ImageEditorSnapshot { is_uv_editor: true, in_edit_mode: true, ..ImageEditorSnapshot::default() };

    snapshot.uv_tools.sync_select = true;

    let ids = ids_of(&snapshot);

    assert!(!ids.iter().any(|id| id == UV_SELECT_MODE), "{ids:?}");
    assert_eq!(ids.iter().filter(|id| id.starts_with(MESH_SELECT_MODE_PREFIX)).count(), 3, "{ids:?}");
}
