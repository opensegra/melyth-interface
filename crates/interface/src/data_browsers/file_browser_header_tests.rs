use crate::data_browsers::file_browser_snapshot::FileSelectBar;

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

#[test]
fn the_file_browser_header_draws_only_its_recorded_menus() {
    let snapshot = FileBrowserSnapshot { kind: BrowserKind::Files, ..FileBrowserSnapshot::default() };
    let ids = drawn_ids(&area_header_rows(&snapshot, true, false));

    assert_eq!(ids, vec!["menu.editor_type", "menu.FILEBROWSER_MT_view", "menu.FILEBROWSER_MT_select"]);
}

#[test]
fn the_asset_browser_header_draws_its_recorded_rows_in_the_reference_s_order() {
    let snapshot = FileBrowserSnapshot {
        kind: BrowserKind::Assets,
        library: "local".to_owned(),
        ..FileBrowserSnapshot::default()
    };
    let ids = drawn_ids(&area_header_rows(&snapshot, true, false));
    let opens = |popup| PressedOperation::FileBrowser(FileBrowserCommand::OpenPopup { popup }).control_id();
    let details = PressedOperation::FileBrowser(FileBrowserCommand::ToggleAssetDetails);

    assert_eq!(
        ids,
        vec![
            "menu.editor_type".to_owned(),
            "menu.ASSETBROWSER_MT_view".to_owned(),
            "menu.ASSETBROWSER_MT_select".to_owned(),
            "menu.ASSETBROWSER_MT_library".to_owned(),
            "menu.ASSETBROWSER_MT_catalog".to_owned(),
            opens(FileBrowserPopover::AssetDisplay),
            SEARCH_PATH.to_owned(),
            opens(FileBrowserPopover::AssetFilter),
            details.control_id(),
        ]
    );
}

#[test]
fn an_operator_dialog_hides_the_editor_type() {
    let snapshot = FileBrowserSnapshot {
        kind: BrowserKind::Files,
        select: Some(FileSelectBar::default()),
        ..FileBrowserSnapshot::default()
    };
    let ids = drawn_ids(&area_header_rows(&snapshot, true, false));

    assert!(!ids.iter().any(|id| id == "menu.editor_type"), "{ids:?}");
}
