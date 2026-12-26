use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::pose_asset_press::{PoseAssetEdit, PoseAssetPress};
use crate::popup::menu_list_spec::{MenuListSpec, MenuRow};
use melyth_action_values::asset_catalog::pose_asset_mode::PoseAssetModifyMode;
use melyth_action_values::asset_catalog::weak_reference::{AssetLibraryType, AssetWeakReference};
use melyth_action_values::operator_connection::OperatorId;

pub const ASSET_BROWSER_CONTEXT_MENU: &str = "ASSETBROWSER_MT_context_menu";
const MODIFY_MENU: &str = "VIEW3D_MT_pose_modify";
const MODIFY_TITLE: &str = "Modify Pose Asset";
const FILE_ICON: &str = "FILE_BLEND";

fn session_row(label: &str, operation: PressedOperation) -> MenuRow {
    MenuRow {
        key: operation.control_id(),
        label: label.to_owned(),
        operation: Some(ChoiceMenuOperation::Session(operation)),
        ..MenuRow::default()
    }
}

fn starting_group(row: MenuRow) -> MenuRow {
    MenuRow { starts_group: true, ..row }
}

fn pose_rows(asset: &AssetWeakReference) -> Vec<MenuRow> {
    let is_editable = matches!(asset.asset_library_type, AssetLibraryType::Local | AssetLibraryType::Custom);
    let pressed = |label: &str, edit: PoseAssetEdit| {
        session_row(label, PressedOperation::PoseAsset(PoseAssetPress { asset: asset.clone(), edit }))
    };
    let editing = |label: &str, edit: PoseAssetEdit| MenuRow { enabled: is_editable, ..pressed(label, edit) };
    let modifies = vec![
        editing("Replace", PoseAssetEdit::Modify(PoseAssetModifyMode::Replace)),
        editing("Add Selected Bones", PoseAssetEdit::Modify(PoseAssetModifyMode::Add)),
        editing("Remove Selected Bones", PoseAssetEdit::Modify(PoseAssetModifyMode::Remove)),
    ];

    vec![
        pressed("Apply Pose", PoseAssetEdit::Apply { flipped: false }),
        pressed("Apply Pose Flipped", PoseAssetEdit::Apply { flipped: true }),
        pressed("Blend Pose", PoseAssetEdit::Blend { flipped: false, held: false }),
        pressed("Blend Pose Flipped", PoseAssetEdit::Blend { flipped: true, held: false }),
        starting_group(pressed("Select Pose Bones", PoseAssetEdit::SelectBones { select: true })),
        pressed("Deselect Pose Bones", PoseAssetEdit::SelectBones { select: false }),
        starting_group(editing("Adjust Pose Asset", PoseAssetEdit::Modify(PoseAssetModifyMode::Adjust))),
        MenuRow {
            key: MODIFY_MENU.to_owned(),
            label: MODIFY_TITLE.to_owned(),
            submenu: modifies,
            ..MenuRow::default()
        },
        editing("Delete Pose Asset", PoseAssetEdit::Delete),
    ]
}

pub fn pose_shelf_menu(asset: &AssetWeakReference) -> MenuListSpec {
    let mut rows = pose_rows(asset);
    let opens = PoseAssetPress { asset: asset.clone(), edit: PoseAssetEdit::OpenFile };

    rows.push(MenuRow {
        icon: Some(FILE_ICON.to_owned()),
        enabled: asset.asset_library_type == AssetLibraryType::Custom,
        starts_group: true,
        ..session_row("Open Melyth File", PressedOperation::PoseAsset(opens))
    });

    MenuListSpec { rows, ..MenuListSpec::default() }
}

pub fn list_pose_rows(menu: &mut MenuListSpec, asset: &AssetWeakReference) {
    let mut rows = pose_rows(asset);

    rows.push(starting_group(session_row(
        "Assign Action",
        PressedOperation::of_operator(OperatorId::ASSET_ASSIGN_ACTION),
    )));

    if let Some(first) = menu.rows.first_mut() {
        first.starts_group = true;
    }

    menu.rows.splice(0..0, rows);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(asset_library_type: AssetLibraryType) -> AssetWeakReference {
        AssetWeakReference {
            asset_library_type,
            asset_library_identifier: String::new(),
            relative_asset_identifier: "Action/Fist".to_owned(),
        }
    }

    fn is_enabled(menu: &MenuListSpec, label: &str) -> bool {
        menu.rows.iter().find(|row| row.label == label).unwrap_or_else(|| panic!("{label}")).enabled
    }

    #[test]
    fn a_built_in_pose_can_be_applied_but_not_changed() {
        let menu = pose_shelf_menu(&asset(AssetLibraryType::Essentials));

        assert!(is_enabled(&menu, "Apply Pose") && is_enabled(&menu, "Select Pose Bones"));
        assert!(!is_enabled(&menu, "Adjust Pose Asset") && !is_enabled(&menu, "Delete Pose Asset"));
        assert!(!is_enabled(&menu, "Open Melyth File"));
        assert!(is_enabled(&pose_shelf_menu(&asset(AssetLibraryType::Local)), "Delete Pose Asset"));
    }

    #[test]
    fn the_pose_rows_come_before_the_browser_s_own() {
        let own = MenuRow { label: "Refresh".to_owned(), ..MenuRow::default() };
        let mut menu = MenuListSpec { rows: vec![own], ..MenuListSpec::default() };

        list_pose_rows(&mut menu, &asset(AssetLibraryType::Local));

        assert_eq!(menu.rows.first().map(|row| row.label.as_str()), Some("Apply Pose"));
        assert_eq!(menu.rows.last().map(|row| (row.label.as_str(), row.starts_group)), Some(("Refresh", true)));
    }
}
