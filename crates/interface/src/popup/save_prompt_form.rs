use crate::popup::form_rows::{FormButton, FormRow, FormSpec};

const PROMPT_TITLE: &str = "Save changes before closing?";
const UNTITLED_PROJECT: &str = "Untitled.melyth";
const PROMPT_WIDTH_POINTS: f32 = 340.0;
const DISCARD_KEY: &str = "save_prompt.discard";
const CANCEL_KEY: &str = "save_prompt.cancel";
const SAVE_KEY: &str = "save_prompt.save";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavePromptAnswer {
    Discard,
    Cancel,
    Save,
}

impl SavePromptAnswer {
    pub const ALL: [SavePromptAnswer; 3] = [Self::Discard, Self::Cancel, Self::Save];

    pub fn control_id(self) -> &'static str {
        match self {
            Self::Discard => DISCARD_KEY,
            Self::Cancel => CANCEL_KEY,
            Self::Save => SAVE_KEY,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Discard => "Don't Save",
            Self::Cancel => "Cancel",
            Self::Save => "Save",
        }
    }

    pub fn of_control(control_id: &str) -> Option<SavePromptAnswer> {
        Self::ALL.into_iter().find(|answer| answer.control_id() == control_id)
    }
}

pub fn save_prompt_form(file_name: Option<&str>) -> FormSpec {
    let buttons = SavePromptAnswer::ALL
        .into_iter()
        .map(|answer| FormButton {
            key: answer.control_id().to_owned(),
            label: answer.label().to_owned(),
            enabled: true,
            default: answer == SavePromptAnswer::Save,
            closes: true,
            disabled_while: None,
        })
        .collect();

    FormSpec {
        title: Some(PROMPT_TITLE.to_owned()),
        rows: vec![
            FormRow::Text { text: file_name.unwrap_or(UNTITLED_PROJECT).to_owned(), secondary: false },
            FormRow::Separator,
            FormRow::Buttons { buttons },
        ],
        width_points: Some(PROMPT_WIDTH_POINTS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_is_the_answer_return_gives() {
        let form = save_prompt_form(Some("scene.melyth"));
        let Some(FormRow::Buttons { buttons }) = form.rows.last() else { panic!("the prompt ends with its answers") };
        let defaults: Vec<&str> =
            buttons.iter().filter(|button| button.default).map(|button| button.label.as_str()).collect();

        assert_eq!(defaults, ["Save"]);
    }

    #[test]
    fn every_button_reads_back_as_its_answer() {
        for answer in SavePromptAnswer::ALL {
            assert_eq!(SavePromptAnswer::of_control(answer.control_id()), Some(answer));
        }

        assert_eq!(SavePromptAnswer::of_control("splash.line.0"), None);
    }
}
