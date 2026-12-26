use crate::popup::form_rows::{FormButton, FormRow, FormSpec};
use crate::popup::popup_reply::PickedValue;

const DIALOG_WIDTH_POINTS: f32 = 300.0;
const NAME_LABEL: &str = "Name";
const NAME_KEY: &str = "name_dialog.name";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameDialogAnswer {
    Cancel,
    Accept,
}

impl NameDialogAnswer {
    pub const ALL: [NameDialogAnswer; 2] = [Self::Cancel, Self::Accept];

    pub fn control_id(self) -> &'static str {
        match self {
            Self::Cancel => "name_dialog.cancel",
            Self::Accept => "name_dialog.accept",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Cancel => "Cancel",
            Self::Accept => "OK",
        }
    }

    pub fn of_control(control_id: &str) -> Option<NameDialogAnswer> {
        Self::ALL.into_iter().find(|answer| answer.control_id() == control_id)
    }
}

pub fn typed_dialog_name(control_id: &str, picked: &PickedValue) -> Option<String> {
    match picked {
        PickedValue::Text(text) if control_id == NAME_KEY => Some(text.clone()),
        _ => None,
    }
}

pub fn name_dialog_form(title: &str, name: &str) -> FormSpec {
    let buttons = NameDialogAnswer::ALL
        .into_iter()
        .map(|answer| FormButton {
            key: answer.control_id().to_owned(),
            label: answer.label().to_owned(),
            enabled: true,
            default: answer == NameDialogAnswer::Accept,
            closes: true,
            disabled_while: None,
        })
        .collect();
    let field = FormRow::TextField {
        key: NAME_KEY.to_owned(),
        label: Some(NAME_LABEL.to_owned()),
        text: name.to_owned(),
        placeholder: None,
        enabled: true,
        focused: true,
        submits: Some(NameDialogAnswer::Accept.control_id().to_owned()),
    };

    FormSpec {
        title: Some(title.to_owned()),
        rows: vec![field, FormRow::Separator, FormRow::Buttons { buttons }],
        width_points: Some(DIALOG_WIDTH_POINTS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_field_answers_as_the_ok_button_does() {
        let form = name_dialog_form("Add Preset", "Mine");
        let Some(FormRow::TextField { key, text, submits, .. }) = form.rows.first() else {
            panic!("the dialog starts with the name")
        };

        assert_eq!(form.title.as_deref(), Some("Add Preset"));
        assert_eq!(text, "Mine");
        assert_eq!(typed_dialog_name(key, &PickedValue::Text("Yours".to_owned())).as_deref(), Some("Yours"));
        assert_eq!(submits.as_deref().and_then(NameDialogAnswer::of_control), Some(NameDialogAnswer::Accept));
    }
}
