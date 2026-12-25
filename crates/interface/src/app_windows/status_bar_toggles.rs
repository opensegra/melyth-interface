use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::app_windows::status_bar_rows::{
    EXTENSIONS_UPDATES_TITLE, MELYTH_VERSION_TITLE, SCENE_DURATION_TITLE, SCENE_STATISTICS_TITLE, STATUS_DURATION_PATH,
    STATUS_EXTENSIONS_UPDATES_PATH, STATUS_MEMORY_PATH, STATUS_STATISTICS_PATH, STATUS_VERSION_PATH,
    SYSTEM_MEMORY_TITLE,
};

pub const STATISTICS_KEY: &str = "statusBarShowsStatistics";
pub const DURATION_KEY: &str = "statusBarShowsDuration";
pub const MEMORY_KEY: &str = "statusBarShowsMemory";
pub const EXTENSIONS_UPDATES_KEY: &str = "statusBarShowsExtensionsUpdates";
pub const VERSION_KEY: &str = "statusBarShowsVersion";

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct StatusBarToggle {
    pub path: String,
    pub title: String,
    pub key: String,
    pub shows_by_default: bool,
}

pub fn shown_status_bar_toggles() -> Vec<StatusBarToggle> {
    vec![
        toggle_row(STATUS_STATISTICS_PATH, SCENE_STATISTICS_TITLE, STATISTICS_KEY, false),
        toggle_row(STATUS_DURATION_PATH, SCENE_DURATION_TITLE, DURATION_KEY, false),
        toggle_row(STATUS_MEMORY_PATH, SYSTEM_MEMORY_TITLE, MEMORY_KEY, false),
        toggle_row(STATUS_EXTENSIONS_UPDATES_PATH, EXTENSIONS_UPDATES_TITLE, EXTENSIONS_UPDATES_KEY, true),
        toggle_row(STATUS_VERSION_PATH, MELYTH_VERSION_TITLE, VERSION_KEY, true),
    ]
}

fn toggle_row(path: &str, title: &str, key: &str, shows_by_default: bool) -> StatusBarToggle {
    StatusBarToggle { path: path.to_owned(), title: title.to_owned(), key: key.to_owned(), shows_by_default }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_status_bar_offers_the_rows_it_draws_in_the_reference_s_order() {
        let toggles = shown_status_bar_toggles();
        let titles: Vec<&str> = toggles.iter().map(|toggle| toggle.title.as_str()).collect();

        assert_eq!(
            titles,
            ["Scene Statistics", "Scene Duration", "System Memory", "Extensions Updates", "Melyth Version"],
            "ed_screens_statusbar_menu_create puts the duration second (screen_ops.cc:6158-6170)"
        );
        assert_eq!(toggles[0].path, "interface.scene_statistics");
        assert_eq!(toggles[0].key, "statusBarShowsStatistics");
        assert!(!toggles[0].shows_by_default, "the factory reference shows no statistics");
        assert_eq!(toggles[1].path, "interface.scene_duration");
        assert_eq!(toggles[1].key, "statusBarShowsDuration");
        assert!(!toggles[1].shows_by_default, "the duration is off until the person asks for it");
        assert_eq!(toggles[2].key, "statusBarShowsMemory");
        assert!(!toggles[2].shows_by_default, "the factory reference shows no memory figure");
        assert_eq!(toggles[3].path, "interface.extensions_updates");
        assert_eq!(toggles[4].path, "interface.melyth_version");
    }
}
