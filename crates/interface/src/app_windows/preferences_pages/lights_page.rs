use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const STUDIO_LIGHTS_LIST: &str = "lights.studio";
pub const MATCAPS_LIST: &str = "lights.matcap";
pub const LIGHT_EDITOR_PANEL: &str = "USERPREF_PT_studiolight_light_editor";
pub const INSTALL_OPERATOR_PREFIX: &str = "preferences.studiolight_install.";
pub const REMOVE_OPERATOR_PREFIX: &str = "preferences.studiolight_uninstall.";
pub const COPY_SETTINGS_OPERATOR_PREFIX: &str = "preferences.studiolight_copy_settings.";
pub const EDITING_PATH: &str = "lights.editing";

pub fn lamp_path(index: usize, field: &str) -> String {
    format!("lights.lamp.{index}.{field}")
}

const LIGHTS_FORM: &str = include_str!("../../../data/interface/forms/preferences_lights.tsv");

pub fn lights_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(LIGHTS_FORM, snapshot)
}
