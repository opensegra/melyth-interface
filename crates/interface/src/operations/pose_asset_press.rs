use melyth_action_values::asset_catalog::pose_asset_mode::PoseAssetModifyMode;
use melyth_action_values::asset_catalog::weak_reference::AssetWeakReference;
use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::actions_asset::pose_library_action::PoseLibraryAction;
use melyth_actions::operator_ids::Action;

const OPEN_MENU_CONTROL: &str = "pose_asset.menu";
const ACTION_GROUP: &str = "Action";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoseAssetEdit {
    Apply { flipped: bool },
    Blend { flipped: bool, held: bool },
    SelectBones { select: bool },
    Modify(PoseAssetModifyMode),
    Delete,
    OpenFile,
    OpenMenu,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PoseAssetPress {
    pub asset: AssetWeakReference,
    pub edit: PoseAssetEdit,
}

impl PoseAssetPress {
    pub fn control_id(&self) -> String {
        let named = |operator: OperatorId, choice: &str| format!("{}.{choice}", operator.idname());
        let turned = |flipped: bool| if flipped { "flipped" } else { "straight" };

        match self.edit {
            PoseAssetEdit::Apply { flipped } => named(OperatorId::POSELIB_APPLY_POSE_ASSET, turned(flipped)),
            PoseAssetEdit::Blend { flipped, .. } => named(OperatorId::POSELIB_BLEND_POSE_ASSET, turned(flipped)),
            PoseAssetEdit::SelectBones { select } => {
                named(OperatorId::POSELIB_POSE_ASSET_SELECT_BONES, if select { "select" } else { "deselect" })
            }
            PoseAssetEdit::Modify(mode) => named(
                OperatorId::POSELIB_ASSET_MODIFY,
                match mode {
                    PoseAssetModifyMode::Adjust => "adjust",
                    PoseAssetModifyMode::Replace => "replace",
                    PoseAssetModifyMode::Add => "add",
                    PoseAssetModifyMode::Remove => "remove",
                },
            ),
            PoseAssetEdit::Delete => OperatorId::POSELIB_ASSET_DELETE.idname().to_owned(),
            PoseAssetEdit::OpenFile => OperatorId::ASSET_OPEN_CONTAINING_BLEND_FILE.idname().to_owned(),
            PoseAssetEdit::OpenMenu => OPEN_MENU_CONTROL.to_owned(),
        }
    }

    pub fn action(&self) -> Option<Action> {
        let asset = self.asset.clone();

        Some(Action::PoseLibrary(match self.edit {
            PoseAssetEdit::Apply { flipped } => PoseLibraryAction::ApplyPoseAsset {
                asset_library_type: Some(asset.asset_library_type),
                asset_library_identifier: Some(asset.asset_library_identifier),
                relative_asset_identifier: asset.relative_asset_identifier,
                blend_factor: None,
                flipped: Some(flipped),
            },
            PoseAssetEdit::SelectBones { select } => {
                PoseLibraryAction::SelectPoseAssetBones { asset, select: Some(select), flipped: None }
            }
            PoseAssetEdit::Modify(mode) => PoseLibraryAction::ModifyPoseAsset { asset, mode: Some(mode) },
            PoseAssetEdit::Delete => PoseLibraryAction::DeletePoseAsset { asset },
            PoseAssetEdit::Blend { .. } | PoseAssetEdit::OpenFile | PoseAssetEdit::OpenMenu => return None,
        }))
    }
}

pub fn is_pose_asset(asset: &AssetWeakReference) -> bool {
    asset.relative_asset_identifier.rsplit('/').nth(1) == Some(ACTION_GROUP)
}

pub fn blended_pose_action(asset: AssetWeakReference, factor: f32, flipped: bool, held: bool) -> Action {
    Action::PoseLibrary(PoseLibraryAction::BlendPoseAsset {
        asset_library_type: Some(asset.asset_library_type),
        asset_library_identifier: Some(asset.asset_library_identifier),
        relative_asset_identifier: asset.relative_asset_identifier,
        blend_factor: Some(factor),
        flipped: Some(flipped),
        release_confirm: Some(held),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::asset_catalog::weak_reference::AssetLibraryType;

    fn press(edit: PoseAssetEdit) -> PoseAssetPress {
        PoseAssetPress {
            asset: AssetWeakReference {
                asset_library_type: AssetLibraryType::Custom,
                asset_library_identifier: "Poses".to_owned(),
                relative_asset_identifier: "hands/Action/Fist".to_owned(),
            },
            edit,
        }
    }

    #[test]
    fn applying_names_the_pressed_asset_and_not_an_active_one() {
        let applied = press(PoseAssetEdit::Apply { flipped: true });

        assert!(is_pose_asset(&applied.asset) && !is_pose_asset(&AssetWeakReference::default()));
        assert_eq!(applied.control_id(), "poselib.apply_pose_asset.flipped");
        assert_eq!(
            applied.action(),
            Some(Action::PoseLibrary(PoseLibraryAction::ApplyPoseAsset {
                asset_library_type: Some(AssetLibraryType::Custom),
                asset_library_identifier: Some("Poses".to_owned()),
                relative_asset_identifier: "hands/Action/Fist".to_owned(),
                blend_factor: None,
                flipped: Some(true),
            }))
        );
    }

    #[test]
    fn a_blend_a_menu_and_a_file_are_left_to_the_session() {
        for edit in
            [PoseAssetEdit::Blend { flipped: false, held: true }, PoseAssetEdit::OpenFile, PoseAssetEdit::OpenMenu]
        {
            assert_eq!(press(edit).action(), None, "{edit:?}");
        }
    }
}
