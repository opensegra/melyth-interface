use melyth_action_values::document::preset_values::PresetValues;
use melyth_engine_session::saved_preset::SavedPreset;

use crate::panels::preset_lists::PresetList;
use crate::popup::form_rows::{FormButton, FormRow, FormSpec};
use crate::popup::popup_reply::PickedValue;

const POPOVER_WIDTH_POINTS: f32 = 220.0;
const NEW_NAME: &str = "New Preset";
const NAME_KEY: &str = "preset_popover.name";
const ADD_KEY: &str = "preset_popover.add";
const APPLY_PREFIX: &str = "preset_popover.apply:";
const REMOVE_PREFIX: &str = "preset_popover.remove:";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PresetPick {
    Apply { key: String },
    Remove { name: String },
    Name(String),
    Add,
}

impl PresetPick {
    pub fn of_pick(control_id: &str, picked: &PickedValue) -> Option<PresetPick> {
        if let Some(key) = control_id.strip_prefix(APPLY_PREFIX) {
            return Some(Self::Apply { key: key.to_owned() });
        }

        if let Some(name) = control_id.strip_prefix(REMOVE_PREFIX) {
            return Some(Self::Remove { name: name.to_owned() });
        }

        match (control_id, picked) {
            (NAME_KEY, PickedValue::Text(text)) => Some(Self::Name(text.clone())),
            (ADD_KEY, _) => Some(Self::Add),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetDraft {
    pub name: String,
    pub refused: Option<&'static str>,
}

impl Default for PresetDraft {
    fn default() -> Self {
        Self { name: NEW_NAME.to_owned(), refused: None }
    }
}

fn form_button(key: String, label: &str, enabled: bool, closes: bool) -> FormButton {
    FormButton { key, label: label.to_owned(), enabled, default: false, closes, disabled_while: None }
}

fn apply_button(key: &str, name: &str, applies: &mut dyn FnMut(&str) -> bool) -> FormButton {
    form_button(format!("{APPLY_PREFIX}{key}"), name, applies(key), true)
}

pub fn preset_form(
    panel: &str,
    list: &PresetList,
    saved: &[SavedPreset],
    draft: &PresetDraft,
    applies: &mut dyn FnMut(&str) -> bool,
) -> FormSpec {
    let mut rows: Vec<FormRow> = Vec::with_capacity(list.presets.len() + saved.len() + 4);

    for preset in &list.presets {
        rows.push(FormRow::Buttons { buttons: vec![apply_button(preset.key, preset.name, applies)] });
    }

    for preset in saved {
        let removes = form_button(format!("{REMOVE_PREFIX}{}", preset.name), "Remove", true, false);

        rows.push(FormRow::Buttons { buttons: vec![apply_button(&preset.key, &preset.name, applies), removes] });
    }

    if PresetValues::saves_presets(panel) {
        rows.push(FormRow::Separator);
        rows.push(FormRow::TextField {
            key: NAME_KEY.to_owned(),
            label: None,
            text: draft.name.clone(),
            placeholder: Some(NEW_NAME.to_owned()),
            enabled: true,
            focused: false,
            submits: Some(ADD_KEY.to_owned()),
        });
        rows.push(FormRow::Buttons { buttons: vec![form_button(ADD_KEY.to_owned(), "Add Preset", true, false)] });
    }

    if let Some(refused) = draft.refused {
        rows.push(FormRow::Text { text: refused.to_owned(), secondary: true });
    }

    FormSpec { title: Some(list.title.to_owned()), rows, width_points: Some(POPOVER_WIDTH_POINTS) }
}

pub fn refusal_text(kind: &str) -> &'static str {
    match kind {
        "preset_needs_name" => "Enter a name first",
        "preset_name_taken" => "A preset already has this name",
        _ => "Nothing here can be saved now",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::preset_lists::preset_list_of;

    const SAFE_AREAS: &str = "CAMERA_PT_safe_areas_presets";
    const FRAME_RATE: &str = "RENDER_MT_framerate_presets";

    fn buttons_of(form: &FormSpec) -> Vec<&FormButton> {
        form.rows
            .iter()
            .filter_map(|row| match row {
                FormRow::Buttons { buttons } => Some(buttons),
                _ => None,
            })
            .flatten()
            .collect()
    }

    fn form_of(panel: &str, saved: &[SavedPreset]) -> FormSpec {
        let Some(list) = preset_list_of(panel) else { panic!("{panel} lists presets") };

        preset_form(panel, list, saved, &PresetDraft::default(), &mut |key| !key.ends_with('9'))
    }

    #[test]
    fn only_a_saved_preset_can_be_removed() {
        let saved = SavedPreset { key: format!("preset.{SAFE_AREAS}.mine"), name: "Mine".to_owned() };
        let form = form_of(SAFE_AREAS, &[saved]);
        let removes: Vec<Option<PresetPick>> = buttons_of(&form)
            .into_iter()
            .filter(|button| button.label == "Remove")
            .map(|button| PresetPick::of_pick(&button.key, &PickedValue::Pressed))
            .collect();

        assert_eq!(removes, [Some(PresetPick::Remove { name: "Mine".to_owned() })]);
    }

    #[test]
    fn a_menu_that_saves_nothing_has_no_name_field() {
        assert!(form_of(FRAME_RATE, &[]).rows.iter().all(|row| !matches!(row, FormRow::TextField { .. })));
        assert!(form_of(SAFE_AREAS, &[]).rows.iter().any(|row| matches!(row, FormRow::TextField { .. })));
    }

    #[test]
    fn a_preset_the_engine_refuses_is_disabled() {
        let form = form_of(SAFE_AREAS, &[]);

        for button in buttons_of(&form) {
            if let Some(PresetPick::Apply { key }) = PresetPick::of_pick(&button.key, &PickedValue::Pressed) {
                assert_eq!(button.enabled, !key.ends_with('9'), "{key}");
            }
        }
    }
}
