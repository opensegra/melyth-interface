use super::*;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelRow;
use crate::viewport_chrome::chrome_command::ChromeMenu;
use crate::viewport_chrome::chrome_mode::MeshSelectKind;
use crate::viewport_chrome::viewport_panels_snapshot::ViewportActiveObject;
use crate::viewport_chrome::viewport_popup_kind::VERTEX_GROUP_SLOTS;

fn operations_of(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Operator { operation, .. } => vec![operation.widget_name()],
            other => operations_of(other.child_rows()),
        })
        .collect()
}

fn inactive_operations_of(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Inactive { children } => operations_of(children),
            other => inactive_operations_of(other.child_rows()),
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

fn chrome_id(command: ChromeCommand) -> String {
    PressedOperation::from(command).control_id()
}

fn header_operations(snapshot: &ViewportChromeSnapshot) -> Vec<String> {
    operations_of(&ViewportHeaderBar::of(snapshot).rows().rows)
}

#[test]
fn the_edit_mesh_header_draws_the_recorded_rows_bound_to_their_values_in_the_reference_s_order() {
    let snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Edit, Some(ChromeObjectKind::Mesh));
    let shown = header_operations(&snapshot);
    let menus: Vec<String> = snapshot
        .header_menus
        .iter()
        .map(|menu| {
            chrome_id(ChromeCommand::OpenMenu {
                menu: ChromeMenu::Recorded(menu.menu_id.clone()),
                options: Vec::new(),
                opener: None,
            })
        })
        .filter(|id| shown.contains(id))
        .collect();
    let mut expected = vec![PressedOperation::EditorTypeMenu.control_id(), "mode".to_owned()];

    expected.extend(MeshSelectKind::ALL.map(|kind| chrome_id(ChromeCommand::select_mesh_mode(kind, false, false))));
    expected.extend(menus);
    expected.extend([
        popover_id(ViewportPopup::TransformOrientations),
        popover_id(ViewportPopup::PivotPoint),
        "setting:tool.use_snap".to_owned(),
        popover_id(ViewportPopup::Snapping),
        "setting:tool.use_proportional_edit".to_owned(),
        popover_id(ViewportPopup::Proportional),
        popover_id(ViewportPopup::ObjectTypes),
        chrome_id(ChromeCommand::ToggleGizmos),
        popover_id(ViewportPopup::Gizmos),
        chrome_id(ChromeCommand::ToggleOverlays),
        popover_id(ViewportPopup::Overlays),
        popover_id(ViewportPopup::ModeOverlays(ModeOverlay::EditMesh)),
        chrome_id(ChromeCommand::ToggleXray),
    ]);
    expected.extend(ViewportShading::ALL.map(|shading| chrome_id(ChromeCommand::SetShading { shading })));
    expected.push(popover_id(ViewportPopup::Shading));

    assert!(snapshot.header_menus.len() > 1, "the edit mesh header has its menus");
    assert_eq!(shown, expected);
}

#[test]
fn object_mode_shows_the_objects_proportional_toggle_and_no_select_modes() {
    let shown = header_operations(&ViewportChromeSnapshot::of_mode(ChromeMode::Object, Some(ChromeObjectKind::Mesh)));

    assert!(shown.contains(&"setting:tool.use_proportional_edit_objects".to_owned()), "{shown:?}");
    assert!(!shown.contains(&"setting:tool.use_proportional_edit".to_owned()), "{shown:?}");
    assert!(!shown.contains(&chrome_id(ChromeCommand::select_mesh_mode(MeshSelectKind::Vertex, false, false))));
}

#[test]
fn paint_modes_bind_the_masks_and_slot_popovers_and_drop_the_transform_group() {
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::WeightPaint, Some(ChromeObjectKind::Mesh));

    snapshot.panels.active_object = Some(ViewportActiveObject { name: "Cube".to_owned(), locked: false });

    let shown = header_operations(&snapshot);
    let face_mask = shown.iter().position(|id| id == "setting:objects[\"Cube\"].data.use_paint_mask");
    let vertex_mask = shown.iter().position(|id| id == "setting:objects[\"Cube\"].data.use_paint_mask_vertex");
    let slots = shown.iter().position(|id| *id == popover_id(ViewportPopup::Table(VERTEX_GROUP_SLOTS)));
    let snapping = shown.iter().position(|id| *id == popover_id(ViewportPopup::SculptSnapping));

    assert!(face_mask < vertex_mask && vertex_mask < slots && slots < snapping, "{shown:?}");
    assert!(face_mask.is_some());
    assert!(!shown.contains(&popover_id(ViewportPopup::TransformOrientations)), "{shown:?}");
}

#[test]
fn hidden_gizmos_and_overlays_dim_their_popovers_through_the_recorded_active_rows() {
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Object, Some(ChromeObjectKind::Mesh));

    snapshot.gizmos_shown = false;
    snapshot.overlays_shown = false;
    snapshot.shading = ViewportShading::Rendered;

    let inactive = inactive_operations_of(&ViewportHeaderBar::of(&snapshot).rows().rows);

    assert!(inactive.contains(&popover_id(ViewportPopup::Gizmos)), "{inactive:?}");
    assert!(inactive.contains(&popover_id(ViewportPopup::Overlays)), "{inactive:?}");
    assert!(inactive.contains(&chrome_id(ChromeCommand::ToggleXray)), "{inactive:?}");
}

#[test]
fn collapsed_menus_draw_one_menu_button_in_place_of_the_menus() {
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Object, Some(ChromeObjectKind::Mesh));

    snapshot.menus_collapsed = true;

    let shown = header_operations(&snapshot);

    assert!(!shown.iter().any(|id| id.contains("VIEW3D_MT_view")), "{shown:?}");
}
