use super::*;
use crate::interface_session::shortcut_capture::centred_popup_spec;
use melyth_action_values::extensions::repository::RepositoryType;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::actions_script::extension_action::ExtensionAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::operator_names::shell_operator_confirmations::ShellOperatorConfirmation;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::popup::popup_reply::StackReply;
use melyth_interface::popup::repository_add_form::{RepositoryAddAnswer, RepositoryDraft};
use melyth_interface::popup::repository_removal::RepositoryRemoval;
use melyth_interface::popup::text_bubble_region::TextBubbleSpec;

const REMOVES_FILES: &str = "remove_files";

pub(super) struct RepositoryDialog {
    popup: PopupId,
    draft: RepositoryDraft,
}

fn removes_files(choice: &OperatorChoice) -> bool {
    choice.free_text() == Some(REMOVES_FILES)
}

impl InterfaceSession {
    pub(super) fn ran_extension_repository(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        match *operator {
            OperatorId::PREFERENCES_EXTENSION_REPO_ADD => {
                let kind = if choice.names(ChoiceWord::Local) { RepositoryType::Local } else { RepositoryType::Remote };

                self.closed_popups();

                Some(self.opened_repository_dialog(RepositoryDraft::of(kind)))
            }
            OperatorId::PREFERENCES_EXTENSION_REPO_REMOVE => {
                let removal = self.repository_removal(choice);

                Some(removal.is_some_and(|removal| self.applied_repository_action(removal.action())))
            }
            _ => None,
        }
    }

    pub(super) fn repository_confirmation(
        &mut self,
        operator: OperatorId,
        choice: &OperatorChoice,
    ) -> Option<ShellOperatorConfirmation> {
        if operator != OperatorId::PREFERENCES_EXTENSION_REPO_REMOVE {
            return None;
        }

        self.repository_removal(choice).map(|removal| removal.confirmation())
    }

    fn repository_removal(&mut self, choice: &OperatorChoice) -> Option<RepositoryRemoval> {
        let snapshot = self.melyth.engine.published_snapshot();
        let active = snapshot.active_extension_repository()?;

        Some(RepositoryRemoval::of_active(active, removes_files(choice)))
    }

    fn opened_repository_dialog(&mut self, draft: RepositoryDraft) -> bool {
        let bounds = self.entry.screen.bounds();
        let spec = centred_popup_spec(bounds.width, bounds.height, PopupContent::Form(draft.form()));
        let Ok((popup, _)) = self.popups.open(spec, &mut self.atlas) else { return false };

        self.dialogs.repository_add = Some(RepositoryDialog { popup, draft });

        true
    }

    pub(super) fn answered_repository_add(&mut self, reply: &StackReply) -> bool {
        let Some(mut dialog) = self.dialogs.repository_add.take() else { return false };
        let mut answer = None;

        for choice in reply.choices.iter().filter(|choice| choice.popup == dialog.popup) {
            dialog.draft.adopt(&choice.control_id, &choice.picked);
            answer = answer.or(RepositoryAddAnswer::of_control(&choice.control_id));
        }

        if answer.is_none() && !reply.closed.contains(&dialog.popup) {
            self.dialogs.repository_add = Some(dialog);

            return false;
        }

        self.repaint_every_region();

        if answer == Some(RepositoryAddAnswer::Create) {
            self.added_repository(&dialog.draft);
        }

        true
    }

    fn added_repository(&mut self, draft: &RepositoryDraft) {
        if let Some(refusal) = draft.refusal() {
            self.opened_centred_report(TextBubbleSpec {
                lines: vec![refusal.to_owned()],
                icon: Some("ERROR".to_owned()),
                icon_tint: None,
                max_width_points: None,
            });

            return;
        }

        self.applied_repository_action(draft.action());
    }

    fn applied_repository_action(&mut self, action: ExtensionAction) -> bool {
        if self.melyth.engine.start_or_apply_action(Action::Extension(action)).is_err() {
            return false;
        }

        self.melyth.note_unpublished_change();
        self.refreshed_areas();

        true
    }
}
