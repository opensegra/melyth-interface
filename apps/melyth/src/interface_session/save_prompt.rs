use super::*;
use crate::interface_session::keymap_page::keymap_preset_confirmation;
use crate::interface_session::shortcut_capture::centred_popup_spec;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_screen::project_files::{ProjectSave, saved_project};
use melyth_interface::popup::confirm_prompt_form::{ConfirmAnswer, asked_confirmation, confirm_prompt_form};
use melyth_interface::popup::form_rows::FormSpec;
use melyth_interface::popup::popup_reply::StackReply;
use melyth_interface::popup::save_prompt_form::{SavePromptAnswer, save_prompt_form};

const ASKS_TO_SAVE_PATH: &str = "PreferencesView.use_save_prompt";

#[derive(Clone, Debug)]
enum HeldStep {
    Confirm(PressedOperation),
    Run(PressedOperation),
    Quit,
}

#[derive(Default)]
pub(super) struct SavePrompt {
    shown: Option<(PopupId, HeldStep)>,
    answered: bool,
    quits: bool,
}

fn replaces_the_project(operator: OperatorId) -> bool {
    matches!(
        operator,
        OperatorId::WM_READ_HOMEFILE | OperatorId::WM_OPEN_MAINFILE | OperatorId::WM_RECOVER_LAST_SESSION
    )
}

impl InterfaceSession {
    pub fn asks_before_closing(&self) -> bool {
        let asks = self.shown_preference(ASKS_TO_SAVE_PATH) != ShownValue::Flag(false);

        asks && self.melyth.engine.history_facts().holds_unsaved_work
    }

    pub fn quits(&self) -> bool {
        self.dialogs.save_prompt.quits
    }

    pub(super) fn note_quitting(&mut self) {
        self.dialogs.save_prompt.quits = true;
    }

    pub fn asked_to_quit(&mut self) {
        if !self.asks_before_closing() || !self.opened_save_prompt(HeldStep::Quit) {
            self.dialogs.save_prompt.quits = true;
        }
    }

    pub(super) fn held_for_save_prompt(&mut self, operation: &PressedOperation) -> bool {
        let Some(operator) = operation.operator() else { return false };

        if operator == OperatorId::WM_QUIT_BLENDER {
            self.asked_to_quit();

            return true;
        }

        if self.dialogs.save_prompt.answered {
            return false;
        }

        if self.asked_to_confirm(operation) {
            return true;
        }

        if !replaces_the_project(operator) || !self.asks_before_closing() {
            return false;
        }

        self.opened_save_prompt(HeldStep::Run(operation.clone()))
    }

    fn asked_to_confirm(&mut self, operation: &PressedOperation) -> bool {
        let PressedOperation::Operator { operator, choice } = operation else { return false };
        let Some(asked) = asked_confirmation(*operator, choice)
            .or_else(|| self.repository_confirmation(*operator, choice))
            .or_else(|| keymap_preset_confirmation(*operator))
        else {
            return false;
        };

        self.opened_prompt(confirm_prompt_form(&asked), HeldStep::Confirm(operation.clone()))
    }

    fn opened_save_prompt(&mut self, step: HeldStep) -> bool {
        let file_name = self
            .melyth
            .engine
            .document_path()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned());

        self.opened_prompt(save_prompt_form(file_name.as_deref()), step)
    }

    fn opened_prompt(&mut self, form: FormSpec, step: HeldStep) -> bool {
        if self.dialogs.save_prompt.shown.is_some() {
            return true;
        }

        let bounds = self.entry.screen.bounds();
        let content = PopupContent::Form(form);

        self.closed_popups();

        let Ok((popup, _)) =
            self.popups.open(centred_popup_spec(bounds.width, bounds.height, content), &mut self.atlas)
        else {
            return false;
        };

        self.dialogs.save_prompt.shown = Some((popup, step));

        true
    }

    pub(super) fn answered_save_prompt(&mut self, reply: &StackReply) -> bool {
        let Some((popup, step)) = self.dialogs.save_prompt.shown.clone() else { return false };
        let pressed: Vec<&str> = reply
            .choices
            .iter()
            .filter(|choice| choice.popup == popup)
            .map(|choice| choice.control_id.as_str())
            .collect();
        let answer = pressed.iter().find_map(|control_id| match ConfirmAnswer::of_control(control_id) {
            Some(ConfirmAnswer::Run) => Some(SavePromptAnswer::Discard),
            Some(ConfirmAnswer::Cancel) => Some(SavePromptAnswer::Cancel),
            None => SavePromptAnswer::of_control(control_id),
        });

        if answer.is_none() && !reply.closed.contains(&popup) {
            return false;
        }

        self.dialogs.save_prompt.shown = None;
        self.repaint_every_region();

        match answer {
            Some(SavePromptAnswer::Discard) => self.took_held_step(step),
            Some(SavePromptAnswer::Save) => {
                if let ProjectSave::Saved(path) = saved_project(&mut self.melyth) {
                    self.noted_recent_file(&path.display().to_string());
                    self.took_held_step(step);
                }
            }
            Some(SavePromptAnswer::Cancel) | None => {}
        }

        true
    }

    fn took_held_step(&mut self, step: HeldStep) {
        match step {
            HeldStep::Quit => self.dialogs.save_prompt.quits = true,
            HeldStep::Confirm(operation) | HeldStep::Run(operation) => {
                self.dialogs.save_prompt.answered = true;
                self.run_operator(&operation);
                self.dialogs.save_prompt.answered = false;
            }
        }
    }
}
