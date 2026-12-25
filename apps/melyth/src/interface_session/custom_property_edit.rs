use super::*;
use crate::interface_session::batch_rename::shows_the_same_rows;
use crate::interface_session::shortcut_capture::centred_popup_spec;
use melyth_actions::operator_ids::Action;
use melyth_interface::panels::custom_property_rows::path_of_choice;
use melyth_interface::popup::custom_property_form::{CustomPropertyAnswer, CustomPropertyDraft};
use melyth_interface::popup::form_rows::FormSpec;
use melyth_interface::popup::popup_reply::StackReply;
use melyth_interface::region::custom_property_reading::{CustomPropertyPath, custom_property_operator_request};

pub(super) struct CustomPropertyDialog {
    popup: PopupId,
    draft: CustomPropertyDraft,
    shown: FormSpec,
}

impl InterfaceSession {
    pub(super) fn ran_custom_property_edit(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        if let Some(action) = custom_property_operator_request(*operator, choice) {
            return Some(self.applied_custom_property_action(action));
        }

        let drafted = match *operator {
            OperatorId::WM_PROPERTIES_EDIT => CustomPropertyDraft::of,
            OperatorId::WM_PROPERTIES_EDIT_VALUE => CustomPropertyDraft::of_value,
            _ => return None,
        };

        let path = CustomPropertyPath::parse(path_of_choice(choice)?)?;
        let snapshot = self.melyth.engine.published_snapshot();
        let draft = drafted(path.owner, path.property(&*snapshot)?);

        self.closed_popups();

        Some(self.opened_custom_property_edit(draft))
    }

    fn opened_custom_property_edit(&mut self, draft: CustomPropertyDraft) -> bool {
        let bounds = self.entry.screen.bounds();
        let shown = draft.form();
        let spec = centred_popup_spec(bounds.width, bounds.height, PopupContent::Form(shown.clone()));
        let Ok((popup, _)) = self.popups.open(spec, &mut self.atlas) else { return false };

        self.dialogs.custom_property = Some(CustomPropertyDialog { popup, draft, shown });

        true
    }

    fn applied_custom_property_action(&mut self, action: Action) -> bool {
        let applied = self.melyth.engine.start_or_apply_action(action).is_ok();

        if applied {
            self.melyth.note_unpublished_change();
            self.refreshed_areas();
        }

        applied
    }

    pub(super) fn answered_custom_property_edit(&mut self, reply: &StackReply) -> bool {
        let Some(mut dialog) = self.dialogs.custom_property.take() else { return false };
        let mut answer = None;
        let mut adopted = false;

        for choice in reply.choices.iter().filter(|choice| choice.popup == dialog.popup) {
            adopted |= dialog.draft.adopted(&choice.control_id, &choice.picked);
            answer = answer.or(CustomPropertyAnswer::of_control(&choice.control_id));
        }

        if answer.is_some() || reply.closed.contains(&dialog.popup) {
            self.repaint_every_region();

            if answer == Some(CustomPropertyAnswer::Confirm) {
                self.applied_custom_property_action(Action::Data(dialog.draft.action()));
            }

            return true;
        }

        if !adopted {
            self.dialogs.custom_property = Some(dialog);

            return false;
        }

        let fresh = dialog.draft.form();

        if shows_the_same_rows(&dialog.shown, &fresh) {
            self.dialogs.custom_property = Some(CustomPropertyDialog { shown: fresh, ..dialog });

            return true;
        }

        self.popups.close(dialog.popup);
        self.repaint_every_region();

        self.opened_custom_property_edit(dialog.draft)
    }
}
