use super::*;
use crate::panels::panel_row::PanelRow;
use crate::viewport_chrome::chrome_command::ChromeMenu;
use crate::viewport_chrome::chrome_mode::ChromeObjectKind;
use crate::viewport_chrome::viewport_panels_snapshot::ViewportActiveObject;
use crate::viewport_chrome::viewport_popup_kind::{BRUSH_SETTINGS, BRUSH_STROKE, SCULPT_REMESH, SCULPT_SYMMETRY};

fn operations_of(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Operator { operation, .. } => vec![operation.widget_name()],
            other => operations_of(other.child_rows()),
        })
        .collect()
}

fn labels_of(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Label { text, .. } => vec![text.clone()],
            other => labels_of(other.child_rows()),
        })
        .collect()
}

fn popover_id(popup: ViewportPopup) -> String {
    PressedOperation::from(ChromeCommand::OpenMenu {
        menu: ChromeMenu::Popover(popup),
        options: Vec::new(),
        opener: None,
    })
    .control_id()
}

fn with_brush_tool(mut snapshot: ViewportChromeSnapshot) -> ViewportChromeSnapshot {
    let title = snapshot
        .tool_groups
        .iter()
        .flat_map(|group| group.slots.iter())
        .flat_map(|slot| slot.members.iter())
        .find(|entry| entry.uses_brushes)
        .map(|entry| entry.title.clone());

    snapshot.active_tool = title;
    snapshot.panels.tool_header.brush_name = Some("Draw".to_owned());
    snapshot.panels.tool_header.dynamic_topology = Some(false);
    snapshot.panels.active_object = Some(ViewportActiveObject { name: "Cube".to_owned(), locked: false });

    snapshot
}

fn tool_header_operations(snapshot: &ViewportChromeSnapshot) -> Vec<String> {
    operations_of(&tool_settings_header_of(snapshot).rows)
}

#[test]
fn the_sculpt_tool_header_binds_the_recorded_brush_symmetry_and_popover_group_rows_in_order() {
    let snapshot = with_brush_tool(ViewportChromeSnapshot::of_mode(ChromeMode::Sculpt, Some(ChromeObjectKind::Mesh)));
    let shown = tool_header_operations(&snapshot);
    let position = |id: &str| {
        shown.iter().position(|shown_id| shown_id == id).unwrap_or_else(|| panic!("{id} missing from {shown:?}"))
    };
    let selector = PressedOperation::of_choice(
        OperatorId::WM_CALL_ASSET_SHELF_POPOVER,
        OperatorChoice::of_parts(vec![ChoicePart::Text("view3d_ast_brush_sculpt".to_owned())]),
    )
    .control_id();
    let mirror_x = format!("setting:{}", object_path("Cube", "data.use_mirror_x"));
    let order = [
        selector,
        popover_id(ViewportPopup::Table(BRUSH_SETTINGS)),
        popover_id(ViewportPopup::Table(BRUSH_STROKE)),
        mirror_x,
        popover_id(ViewportPopup::Table(SCULPT_SYMMETRY)),
        PressedOperation::from(ChromeCommand::ToggleDynamicTopology).control_id(),
        popover_id(ViewportPopup::Table(SCULPT_DYNTOPO)),
        popover_id(ViewportPopup::Table(SCULPT_REMESH)),
    ];
    let positions: Vec<usize> = order.iter().map(|id| position(id)).collect();

    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{order:?} out of order in {shown:?}");
    assert!(!shown.contains(&popover_id(ViewportPopup::ToolOptions)));
}

#[test]
fn edit_mesh_draws_the_mesh_mirror_toggles_and_the_tool_options_but_no_brush_rows() {
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Edit, Some(ChromeObjectKind::Mesh));

    snapshot.panels.active_object = Some(ViewportActiveObject { name: "Cube".to_owned(), locked: false });

    let shown = tool_header_operations(&snapshot);

    for axis in ["x", "y", "z"] {
        let mirror = format!("setting:{}", object_path("Cube", &format!("data.use_mirror_{axis}")));

        assert!(shown.contains(&mirror), "{mirror} missing from {shown:?}");
    }

    assert!(shown.contains(&popover_id(ViewportPopup::ToolOptions)));
    assert!(!shown.contains(&popover_id(ViewportPopup::Table(BRUSH_SETTINGS))));
    assert!(!shown.contains(&popover_id(ViewportPopup::Table(SCULPT_SYMMETRY))));
}

#[test]
fn object_mode_draws_no_mirror_toggles_and_no_brush_popovers() {
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Object, Some(ChromeObjectKind::Mesh));

    snapshot.panels.active_object = Some(ViewportActiveObject { name: "Cube".to_owned(), locked: false });

    let shown = tool_header_operations(&snapshot);

    assert!(!shown.iter().any(|id| id.contains("use_mirror_")), "{shown:?}");
    assert!(shown.contains(&popover_id(ViewportPopup::ToolOptions)));
}

#[test]
fn a_transform_readout_replaces_the_tool_header_with_its_text_from_the_form_table() {
    let mut snapshot =
        with_brush_tool(ViewportChromeSnapshot::of_mode(ChromeMode::Sculpt, Some(ChromeObjectKind::Mesh)));

    snapshot.panels.transform_readout = Some("D: 1.0 m".to_owned());

    let header = tool_settings_header_of(&snapshot);

    assert_eq!(labels_of(&header.rows), vec!["D: 1.0 m".to_owned()]);
    assert!(operations_of(&header.rows).is_empty());
}
