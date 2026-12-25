use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const STUDIO_LIGHT_BUTTON_WINDOW: &str = "studio_light_button";
pub const STUDIO_LIGHT_CHOOSER_WINDOW: &str = "studio_light_chooser";
pub const LIGHTS_LIST: &str = "studio_light.lights";
pub const CHOSEN_PATH: &str = "studio_light.chosen";
pub const OPEN_CHOOSER_OPERATOR: &str = "studio_light.open";
pub const CHOOSE_PREFIX: &str = "studio_light.choose.";
const SHOWN_PICTURE_TEXT: &str = "studio_light.shown_picture";
const SHOWN_LABEL_TEXT: &str = "studio_light.shown_label";

const BUTTON_FORM: &str = include_str!("../../../data/interface/forms/dialog_studio_light_button.tsv");
const CHOOSER_FORM: &str = include_str!("../../../data/interface/forms/dialog_studio_light_chooser.tsv");

fn chosen_light(snapshot: &AppWindowSnapshot) -> Option<&ListedEntry> {
    let chosen = snapshot.choice(CHOSEN_PATH);

    snapshot.listed_entry(LIGHTS_LIST, chosen).or_else(|| snapshot.list(LIGHTS_LIST).first())
}

pub fn studio_light_button_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    let light = chosen_light(snapshot);
    let shown_label = light.map_or(snapshot.choice(CHOSEN_PATH), |light| light.label.as_str());
    let mut shown = snapshot.clone().with_text(SHOWN_LABEL_TEXT, shown_label);

    if let Some(light) = light.filter(|light| light.picture != 0) {
        shown = shown.with_text(SHOWN_PICTURE_TEXT, &light.picture.to_string());
    }

    form_of_table(BUTTON_FORM, &shown)
}

pub fn studio_light_chooser_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(CHOOSER_FORM, snapshot)
}
