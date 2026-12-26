use super::*;
use crate::interface_session::batch_rename::BatchRenameDialog;
use crate::interface_session::clear_recent::ClearRecentDialog;
use crate::interface_session::custom_property_edit::CustomPropertyDialog;
use crate::interface_session::extension_repositories::RepositoryDialog;
use crate::interface_session::menu_search::MenuSearchDialog;
use crate::interface_session::name_dialog::NameDialog;
use crate::interface_session::preset_popover::PresetPopover;
use crate::interface_session::property_drivers::DriverPopover;
use crate::interface_session::save_prompt::SavePrompt;
use crate::interface_session::stroke_eyedropper::OpenStrokeEyedropper;
use crate::interface_session::window_commands::WindowCommands;
use melyth_interface::popup::popup_reply::StackReply;
use melyth_interface_orchestrator::marker_drag::MarkerDrag;
use melyth_interface_orchestrator::pose_blend_drag::PoseBlendDrag;
use melyth_interface_orchestrator::value_drag::ValueDrag;
use std::process::Child;

#[derive(Default)]
pub(super) struct SessionDialogs {
    pub(super) save_prompt: SavePrompt,
    pub(super) window_commands: WindowCommands,
    pub(super) batch_rename: Option<BatchRenameDialog>,
    pub(super) clear_recent: Option<ClearRecentDialog>,
    pub(super) repository_add: Option<RepositoryDialog>,
    pub(super) driver_popover: Option<DriverPopover>,
    pub(super) custom_property: Option<CustomPropertyDialog>,
    pub(super) preset_popover: Option<PresetPopover>,
    pub(super) name_dialog: Option<NameDialog>,
    pub(super) menu_search: MenuSearchDialog,
    pub(super) value_drag: Option<ValueDrag>,
    pub(super) marker_drag: Option<MarkerDrag>,
    pub(super) pose_blend: Option<PoseBlendDrag>,
    pub(super) asset_file_windows: Vec<Child>,
    pub(super) stroke_eyedropper: Option<OpenStrokeEyedropper>,
    pub(super) image_open_area: Option<(String, i64)>,
    pub(super) sound_open_strip: Option<String>,
}

impl InterfaceSession {
    pub(super) fn answered_dialog(&mut self, reply: &StackReply) -> bool {
        self.answered_save_prompt(reply)
            || self.answered_batch_rename(reply)
            || self.answered_clear_recent(reply)
            || self.answered_repository_add(reply)
            || self.answered_driver_popover(reply)
            || self.answered_custom_property_edit(reply)
            || self.answered_preset_popover(reply)
            || self.answered_name_dialog(reply)
            || self.answered_menu_search(reply)
    }
}
