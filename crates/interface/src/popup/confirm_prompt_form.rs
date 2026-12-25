use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::operator_names::shell_operator_confirmations::{ShellOperatorConfirmation, confirmation_of};

use crate::popup::form_rows::{FormButton, FormRow, FormSpec};

const PROMPT_WIDTH_POINTS: f32 = 340.0;
const CANCEL_LABEL: &str = "Cancel";
const CANCEL_KEY: &str = "confirm_prompt.cancel";
const RUN_KEY: &str = "confirm_prompt.run";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmAnswer {
    Cancel,
    Run,
}

impl ConfirmAnswer {
    pub fn control_id(self) -> &'static str {
        match self {
            Self::Cancel => CANCEL_KEY,
            Self::Run => RUN_KEY,
        }
    }

    pub fn of_control(control_id: &str) -> Option<ConfirmAnswer> {
        [Self::Cancel, Self::Run].into_iter().find(|answer| answer.control_id() == control_id)
    }
}

pub fn asked_confirmation(operator: OperatorId, choice: &OperatorChoice) -> Option<ShellOperatorConfirmation> {
    if choice.names(ChoiceWord::NoConfirm) {
        return None;
    }

    confirmation_of(operator.idname())
}

fn button_of(answer: ConfirmAnswer, label: &str) -> FormButton {
    FormButton {
        key: answer.control_id().to_owned(),
        label: label.to_owned(),
        enabled: true,
        default: answer == ConfirmAnswer::Run,
        closes: true,
        disabled_while: None,
    }
}

pub fn confirm_prompt_form(asked: &ShellOperatorConfirmation) -> FormSpec {
    let message = asked.message.iter().map(|text| FormRow::Text { text: text.clone(), secondary: true });
    let buttons = vec![button_of(ConfirmAnswer::Cancel, CANCEL_LABEL), button_of(ConfirmAnswer::Run, &asked.action)];

    FormSpec {
        title: Some(asked.prompt.clone()),
        rows: message.chain([FormRow::Separator, FormRow::Buttons { buttons }]).collect(),
        width_points: Some(PROMPT_WIDTH_POINTS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deleting_markers_asks_unless_the_key_says_not_to() {
        let asked = asked_confirmation(OperatorId::MARKER_DELETE, &OperatorChoice::NONE);

        assert_eq!(asked.map(|asked| asked.action), Some("Delete".to_owned()));
        assert_eq!(
            asked_confirmation(OperatorId::MARKER_DELETE, &OperatorChoice::of_word(ChoiceWord::NoConfirm)),
            None
        );
        assert_eq!(asked_confirmation(OperatorId::OBJECT_DELETE, &OperatorChoice::NONE), None);
    }

    #[test]
    fn the_prompt_ends_with_cancel_and_the_operation_s_own_word() {
        let asked = asked_confirmation(OperatorId::WM_REVERT_MAINFILE, &OperatorChoice::NONE)
            .unwrap_or_else(|| panic!("reverting asks first"));
        let form = confirm_prompt_form(&asked);
        let Some(FormRow::Buttons { buttons }) = form.rows.last() else { panic!("the prompt ends with its answers") };

        assert_eq!(buttons.iter().map(|button| button.label.as_str()).collect::<Vec<_>>(), ["Cancel", "Revert"]);
        assert!(buttons[1].default);
    }
}
