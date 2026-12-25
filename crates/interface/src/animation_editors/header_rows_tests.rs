use crate::animation_editors::animation_editor_paths::{
    AREA_AUTO_NORMALIZE, AREA_MODE, AREA_NORMALIZE, AREA_ONLY_ERRORS, AREA_ONLY_SELECTED, AREA_PIVOT, AREA_SHOW_HIDDEN,
    AREA_SHOW_MISSING_NLA, AREA_SHOWS_OVERLAYS, PROPORTIONAL_ACTION, PROPORTIONAL_CURVES, SNAP_KEYS,
};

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

fn ids_of(editor: AnimationEditorKind) -> Vec<String> {
    let (rows, _shown) = header_rows((editor, true), &AnimationEditorsSnapshot::default());

    drawn_ids(&rows)
}

#[test]
fn the_dope_sheet_header_draws_its_recorded_rows_in_the_reference_s_order() {
    assert_eq!(
        ids_of(AnimationEditorKind::DopeSheet),
        vec![
            "menu.editor_type",
            AREA_MODE,
            "menu.DOPESHEET_MT_view",
            "menu.DOPESHEET_MT_select",
            "menu.DOPESHEET_MT_marker",
            "menu.DOPESHEET_MT_channel",
            "menu.DOPESHEET_MT_key",
            AREA_ONLY_SELECTED,
            AREA_SHOW_HIDDEN,
            AREA_ONLY_ERRORS,
            "menu.DOPESHEET_PT_filters",
            SNAP_KEYS,
            "menu.DOPESHEET_PT_snapping",
            PROPORTIONAL_ACTION,
            "menu.DOPESHEET_PT_proportional_edit",
            AREA_SHOWS_OVERLAYS,
            "menu.DOPESHEET_PT_overlay",
        ]
    );
}

#[test]
fn the_graph_header_draws_its_recorded_rows_in_the_reference_s_order() {
    assert_eq!(
        ids_of(AnimationEditorKind::Graph),
        vec![
            "menu.editor_type",
            "menu.GRAPH_MT_view",
            "menu.GRAPH_MT_select",
            "menu.GRAPH_MT_marker",
            "menu.GRAPH_MT_channel",
            "menu.GRAPH_MT_key",
            AREA_NORMALIZE,
            AREA_AUTO_NORMALIZE,
            AREA_ONLY_SELECTED,
            AREA_SHOW_HIDDEN,
            AREA_ONLY_ERRORS,
            "arriving.#2758.Create Ghost Curves",
            "menu.GRAPH_PT_filters",
            AREA_PIVOT,
            SNAP_KEYS,
            "menu.GRAPH_PT_snapping",
            PROPORTIONAL_CURVES,
            "menu.GRAPH_PT_proportional_edit",
        ]
    );
}

#[test]
fn the_drivers_header_drops_the_marker_menu_and_snaps_driver_keys() {
    let ids = ids_of(AnimationEditorKind::Drivers);

    assert!(!ids.iter().any(|id| id == "menu.GRAPH_MT_marker"), "{ids:?}");
    assert!(ids.iter().any(|id| id == "menu.GRAPH_PT_driver_snapping"), "{ids:?}");
}

#[test]
fn the_nla_header_draws_its_recorded_rows_in_the_reference_s_order() {
    assert_eq!(
        ids_of(AnimationEditorKind::NonlinearAnimation),
        vec![
            "menu.editor_type",
            "menu.NLA_MT_view",
            "menu.NLA_MT_select",
            "menu.NLA_MT_marker",
            "menu.NLA_MT_add",
            "menu.NLA_MT_tracks",
            "menu.NLA_MT_strips",
            AREA_ONLY_SELECTED,
            AREA_SHOW_HIDDEN,
            AREA_SHOW_MISSING_NLA,
            "menu.NLA_PT_filters",
            SNAP_KEYS,
            "menu.NLA_PT_snapping",
        ]
    );
}
