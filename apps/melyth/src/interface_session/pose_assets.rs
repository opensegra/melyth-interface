use super::*;
use crate::interface_session::name_dialog::NamedThing;
use melyth_actions::actions_asset::pose_library_action::PoseLibraryAction;
use melyth_actions::operator_ids::Action;

impl InterfaceSession {
    pub(super) fn ran_pose_asset_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        if let PressedOperation::PoseAsset(press) = operation {
            return Some(self.ran_pose_asset_press(press));
        }

        let PressedOperation::Operator { operator, choice } = operation else { return None };

        let asks_for_a_name = *operator == OperatorId::POSELIB_CREATE_POSE_ASSET && choice.text().is_empty();

        asks_for_a_name.then(|| self.opened_name_dialog(NamedThing::PoseAsset))
    }

    pub(super) fn created_pose_asset(&mut self, pose_name: String) -> bool {
        let creation =
            PoseLibraryAction::CreatePoseAsset { pose_name, asset_library_reference: None, catalog_path: None };

        if let Err(refusal) = self.melyth.engine.apply_action(Action::PoseLibrary(creation)) {
            return self.reported_sentence("ERROR", refusal.to_string());
        }

        self.melyth.note_unpublished_change();
        self.repaint_every_window();
        self.refreshed_areas();

        true
    }
}
