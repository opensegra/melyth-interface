use super::*;
use crate::interface_session::shortcut_capture::centred_popup_spec;
use melyth_action_values::rigging::preferences::batch_rename::RenameDataType;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::popup::batch_rename_form::{BatchRenameAnswer, BatchRenameDraft};
use melyth_interface::popup::form_rows::{FormRow, FormSpec};
use melyth_interface::popup::popup_reply::StackReply;
use melyth_interface::popup::text_bubble_region::TextBubbleSpec;

pub(super) struct BatchRenameDialog {
    popup: PopupId,
    draft: BatchRenameDraft,
    shown: FormSpec,
}

pub(super) fn shows_the_same_rows(shown: &FormSpec, fresh: &FormSpec) -> bool {
    shown.rows.len() == fresh.rows.len()
        && shown.rows.iter().zip(&fresh.rows).all(|(before, after)| match (before, after) {
            (FormRow::Text { text: before, .. }, FormRow::Text { text: after, .. }) => before == after,
            (FormRow::Toggle { enabled: before, .. }, FormRow::Toggle { enabled: after, .. }) if before != after => {
                false
            }
            _ => before.key() == after.key(),
        })
}

impl InterfaceSession {
    pub(super) fn ran_batch_rename(&mut self, operation: &PressedOperation) -> Option<bool> {
        if operation.operator()? != OperatorId::WM_BATCH_RENAME {
            return None;
        }

        let over_outliner = matches!(self.hovered_screen_editor(), Some(ScreenEditor::Outliner { .. }));
        let data_type = if over_outliner { RenameDataType::Collection } else { RenameDataType::Object };

        self.closed_popups();

        Some(self.opened_batch_rename(BatchRenameDraft::of(data_type)))
    }

    fn batch_rename_form(&mut self, draft: &BatchRenameDraft) -> FormSpec {
        let snapshot = self.melyth.engine.published_snapshot();
        let target_count = snapshot.rename_target_count(draft.data_type, draft.source);

        draft.form(target_count, &draft.refusals(&*snapshot))
    }

    fn opened_batch_rename(&mut self, draft: BatchRenameDraft) -> bool {
        let bounds = self.entry.screen.bounds();
        let shown = self.batch_rename_form(&draft);
        let spec = centred_popup_spec(bounds.width, bounds.height, PopupContent::Form(shown.clone()));
        let Ok((popup, _)) = self.popups.open(spec, &mut self.atlas) else { return false };

        self.dialogs.batch_rename = Some(BatchRenameDialog { popup, draft, shown });

        true
    }

    pub(super) fn answered_batch_rename(&mut self, reply: &StackReply) -> bool {
        let Some(mut dialog) = self.dialogs.batch_rename.take() else { return false };
        let mut answer = None;
        let mut adopted = false;

        for choice in reply.choices.iter().filter(|choice| choice.popup == dialog.popup) {
            adopted |= dialog.draft.adopted(&choice.control_id, &choice.picked);
            answer = answer.or(BatchRenameAnswer::of_control(&choice.control_id));
        }

        if answer.is_some() || reply.closed.contains(&dialog.popup) {
            self.repaint_every_region();

            if answer == Some(BatchRenameAnswer::Confirm) {
                self.renamed_in_batch(&dialog.draft);
            }

            return true;
        }

        if !adopted {
            self.dialogs.batch_rename = Some(dialog);

            return false;
        }

        let fresh = self.batch_rename_form(&dialog.draft);

        if shows_the_same_rows(&dialog.shown, &fresh) {
            self.dialogs.batch_rename = Some(BatchRenameDialog { shown: fresh, ..dialog });

            return true;
        }

        self.popups.close(dialog.popup);
        self.repaint_every_region();

        self.opened_batch_rename(dialog.draft)
    }

    fn renamed_in_batch(&mut self, draft: &BatchRenameDraft) {
        let refusals = draft.refusals(&*self.melyth.engine.published_snapshot());

        if let Some(refusal) = refusals.into_iter().flatten().next() {
            self.opened_centred_report(TextBubbleSpec {
                lines: vec![refusal],
                icon: Some("ERROR".to_owned()),
                icon_tint: None,
                max_width_points: None,
            });

            return;
        }

        if self.melyth.engine.start_or_apply_action(Action::Interface(draft.action())).is_ok() {
            self.melyth.note_unpublished_change();
            self.refreshed_areas();
        }
    }
}
