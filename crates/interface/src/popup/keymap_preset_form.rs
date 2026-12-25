use crate::popup::form_rows::{FormButton, FormRow, FormSpec};
use crate::popup::popup_reply::PickedValue;

const DIALOG_TITLE: &str = "Add Custom Keymap Configuration";
const DIALOG_WIDTH_POINTS: f32 = 300.0;
const NAME_LABEL: &str = "Name";
const NAME_KEY: &str = "keymap_preset.name";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeymapPresetAnswer {
    Cancel,
    Add,
}

impl KeymapPresetAnswer {
    pub const ALL: [KeymapPresetAnswer; 2] = [Self::Cancel, Self::Add];

    pub fn control_id(self) -> &'static str {
        match self {
            Self::Cancel => "keymap_preset.cancel",
            Self::Add => "keymap_preset.add",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Cancel => "Cancel",
            Self::Add => "OK",
        }
    }

    pub fn of_control(control_id: &str) -> Option<KeymapPresetAnswer> {
        Self::ALL.into_iter().find(|answer| answer.control_id() == control_id)
    }
}

pub fn typed_preset_name(control_id: &str, picked: &PickedValue) -> Option<String> {
    match picked {
        PickedValue::Text(text) if control_id == NAME_KEY => Some(text.clone()),
        _ => None,
    }
}

pub fn keymap_preset_form(name: &str) -> FormSpec {
    let buttons = KeymapPresetAnswer::ALL
        .into_iter()
        .map(|answer| FormButton {
            key: answer.control_id().to_owned(),
            label: answer.label().to_owned(),
            enabled: true,
            default: answer == KeymapPresetAnswer::Add,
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
        submits: Some(KeymapPresetAnswer::Add.control_id().to_owned()),
    };

    FormSpec {
        title: Some(DIALOG_TITLE.to_owned()),
        rows: vec![field, FormRow::Separator, FormRow::Buttons { buttons }],
        width_points: Some(DIALOG_WIDTH_POINTS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_field_answers_as_the_ok_button_does() {
        let form = keymap_preset_form("Mine");
        let Some(FormRow::TextField { key, text, submits, .. }) = form.rows.first() else {
            panic!("the dialog starts with the name")
        };

        assert_eq!(text, "Mine");
        assert_eq!(typed_preset_name(key, &PickedValue::Text("Yours".to_owned())).as_deref(), Some("Yours"));
        assert_eq!(submits.as_deref().and_then(KeymapPresetAnswer::of_control), Some(KeymapPresetAnswer::Add));
    }
}
