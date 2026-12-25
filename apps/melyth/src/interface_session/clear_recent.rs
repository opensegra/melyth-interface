use super::*;
use crate::interface_session::shortcut_capture::centred_popup_spec;
use melyth_interface::popup::clear_recent_form::{ClearRecentAnswer, RecentFilesRemoved, clear_recent_form};
use melyth_interface::popup::popup_reply::StackReply;
use std::path::Path;

pub(super) struct ClearRecentDialog {
    popup: PopupId,
    removed: RecentFilesRemoved,
}

impl InterfaceSession {
    pub(super) fn ran_clear_recent(&mut self, operation: &PressedOperation) -> Option<bool> {
        if operation.operator()? != OperatorId::WM_CLEAR_RECENT_FILES {
            return None;
        }

        self.closed_popups();

        let bounds = self.entry.screen.bounds();
        let spec = centred_popup_spec(bounds.width, bounds.height, PopupContent::Form(clear_recent_form()));
        let Ok((popup, _)) = self.popups.open(spec, &mut self.atlas) else { return Some(false) };

        self.dialogs.clear_recent = Some(ClearRecentDialog { popup, removed: RecentFilesRemoved::default() });

        Some(true)
    }

    pub(super) fn answered_clear_recent(&mut self, reply: &StackReply) -> bool {
        let Some(mut dialog) = self.dialogs.clear_recent.take() else { return false };
        let mut answer = None;

        for choice in reply.choices.iter().filter(|choice| choice.popup == dialog.popup) {
            dialog.removed = RecentFilesRemoved::of_pick(&choice.control_id, &choice.picked).unwrap_or(dialog.removed);
            answer = answer.or(ClearRecentAnswer::of_control(&choice.control_id));
        }

        if answer.is_none() && !reply.closed.contains(&dialog.popup) {
            self.dialogs.clear_recent = Some(dialog);

            return false;
        }

        self.repaint_every_region();

        if answer == Some(ClearRecentAnswer::Confirm) {
            let kept = dialog.removed.kept_files(&self.user_state.recent_files, |path| Path::new(path).exists());

            self.user_state.recent_files = kept;
            self.wrote_user_state();
        }

        true
    }
}
