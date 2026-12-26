use super::*;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_actions::keymap::keymap_binding::{BlenderKeymap, KeymapChoices};
use melyth_actions::keymap_requests::held_keymap::HeldKeymap;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::editable_theme::ThemePresetStore;
use melyth_foundation::interface_theme::theme_store::{read_theme_store, with_theme_store};
use melyth_interface::app_windows::preferences_pages::interface_page::{ICON_SET_PATH, INTERFACE_STYLE_PATH};
use melyth_interface::preferences_editor::engine_preferences::PreferenceGroup;
use melyth_interface::preferences_editor::preferences_header::{AUTO_SAVE_PATH, DIRTY_PATH, SKIP_SAVE_ON_EXIT_PATH};
use melyth_interface::preferences_editor::preferences_values::preference_value;
use melyth_interface::view_state::annotate_options::ANNOTATE_PREFERENCES;
use melyth_json_edge::json_files::{read_json_file, write_json_file};
use serde::{Deserialize, Serialize};

pub(super) const SHORTCUTS_PATH: &str = "Preferences.keymap";
const TEMPLATE_ONLY: &str = "use_factory_startup_app_template_only";
const PREFERENCES_FILE: &str = "preferences.json";
const UNSAVED_ROOTS: [&str; 3] = ["SpacePreferences.", "WindowManager.", "KeyMap."];
const UNSAVED_PATHS: [&str; 4] = [DIRTY_PATH, SKIP_SAVE_ON_EXIT_PATH, INTERFACE_STYLE_PATH, ICON_SET_PATH];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedPreferences {
    settings: BTreeMap<String, ShownValue>,
    shortcuts: BTreeMap<String, String>,
    keymap: KeymapChoices,
    active_keymap_preset: Option<String>,
    theme: Option<ThemePresetStore>,
}

fn is_saved(path: &str) -> bool {
    !UNSAVED_PATHS.contains(&path) && !UNSAVED_ROOTS.iter().any(|root| path.starts_with(root))
}

fn changed_settings(values: &HashMap<String, ShownValue>) -> BTreeMap<String, ShownValue> {
    let standard = default_preferences_state().window.values;

    values
        .iter()
        .filter(|(path, shown)| is_saved(path) && standard.get(*path) != Some(*shown))
        .map(|(path, shown)| (path.clone(), shown.clone()))
        .collect()
}

fn changed_theme() -> Option<ThemePresetStore> {
    read_theme_store(|store, shade| (*store != ThemePresetStore::new(shade)).then(|| store.clone())).ok().flatten()
}

fn adopted_theme(theme: Option<ThemePresetStore>) {
    let adopted = with_theme_store(|store, shade| *store = theme.unwrap_or_else(|| ThemePresetStore::new(shade)));

    if let Err(error) = adopted {
        println!("the saved theme was not adopted: {error}");
    }
}

impl SavedPreferences {
    fn of_session(values: &HashMap<String, ShownValue>) -> Self {
        let overrides = HeldKeymap::change_overrides(|_| {});

        Self {
            settings: changed_settings(values),
            shortcuts: overrides.decoded(BlenderKeymap::OVERRIDES_KEY).unwrap_or_default(),
            keymap: HeldKeymap::read(|keymap| keymap.choices().clone()),
            active_keymap_preset: HeldKeymap::preset_store().active,
            theme: changed_theme(),
        }
    }
}

impl InterfaceSession {
    fn preferences_file(&self) -> Option<PathBuf> {
        self.beside_recovery_folder(PREFERENCES_FILE)
    }

    pub(super) fn has_saved_preferences(&self) -> bool {
        self.preferences_file().is_some_and(|path| path.exists())
    }

    fn preference_flag(&self, path: &str) -> bool {
        self.shown_preference(path) == ShownValue::Flag(true)
    }

    pub(super) fn shown_preference(&self, path: &str) -> ShownValue {
        preference_value(path, &self.preferences_state.window.values)
    }

    pub(super) fn sent_preferences(&mut self, groups: &[PreferenceGroup]) {
        for group in groups {
            let action = group.action(&self.preferences_state.window.values);

            match self.melyth.engine.apply_action(action) {
                Ok(_) => self.melyth.note_unpublished_change(),
                Err(error) => println!("the engine did not take the {group:?} preferences: {error:?}"),
            }
        }
    }

    pub(super) fn note_changed_preferences<'path>(&mut self, paths: impl Iterator<Item = &'path str>) {
        if paths.into_iter().any(is_saved) {
            self.marked_preferences(DIRTY_PATH, true);
        }
    }

    fn marked_preferences(&mut self, path: &str, marked: bool) {
        self.preferences_state.window.values.insert(path.to_owned(), ShownValue::Flag(marked));
    }

    fn adopted_preferences(&mut self, saved: SavedPreferences) {
        self.preferences_state = default_preferences_state();
        self.preferences_state.window.values.extend(saved.settings);

        HeldKeymap::load(&saved.shortcuts, saved.keymap);
        HeldKeymap::mark_active_preset(saved.active_keymap_preset.as_deref());
        adopted_theme(saved.theme);
        self.sent_preferences(&PreferenceGroup::ALL);
        self.adopted_annotate_preferences(ANNOTATE_PREFERENCES.iter().map(|(path, _)| *path));
    }

    fn redrawn_preferences(&mut self) {
        if let Err(error) = self.note_drawn_interface() {
            println!("the preferences were not drawn: {error}");
        }

        self.refreshed_areas();
    }

    pub fn load_saved_preferences(&mut self) {
        let Some(path) = self.preferences_file().filter(|path| path.exists()) else { return };

        match read_json_file::<SavedPreferences>(&path) {
            Ok(saved) => {
                self.adopted_preferences(saved);
                self.recovery.preferences = SavedPreferences::of_session(&self.preferences_state.window.values);
            }
            Err(error) => {
                println!("the saved preferences were not read: {error}");
                self.marked_preferences(SKIP_SAVE_ON_EXIT_PATH, true);
            }
        }
    }

    fn saved_preferences(&mut self) -> bool {
        let Some(path) = self.preferences_file() else { return false };
        let saved = SavedPreferences::of_session(&self.preferences_state.window.values);

        if let Err(error) = write_json_file(&path, &saved) {
            println!("the preferences were not saved: {error}");

            return false;
        }

        self.recovery.preferences = saved;
        self.marked_preferences(DIRTY_PATH, false);
        self.marked_preferences(SKIP_SAVE_ON_EXIT_PATH, false);
        self.repaint_every_window();

        true
    }

    pub(super) fn saved_preferences_on_quit(&mut self) -> bool {
        if !self.preference_flag(AUTO_SAVE_PATH) || self.preference_flag(SKIP_SAVE_ON_EXIT_PATH) {
            return false;
        }
        if SavedPreferences::of_session(&self.preferences_state.window.values) == self.recovery.preferences {
            return false;
        }

        self.saved_preferences()
    }

    fn reverted_preferences(&mut self) -> bool {
        let Some(path) = self.preferences_file() else { return false };

        if path.exists() {
            self.load_saved_preferences();
        } else {
            self.adopted_preferences(SavedPreferences::default());
        }

        self.redrawn_preferences();

        true
    }

    pub(super) fn loaded_factory_preferences_of(&mut self, choice: &OperatorChoice) -> bool {
        if choice.free_text() != Some(TEMPLATE_ONLY) {
            return self.loaded_factory_preferences();
        }

        let reverted = self.reverted_preferences();

        self.marked_preferences(DIRTY_PATH, true);

        reverted
    }

    pub(super) fn loaded_factory_preferences(&mut self) -> bool {
        self.adopted_preferences(SavedPreferences::default());
        self.marked_preferences(DIRTY_PATH, true);
        self.marked_preferences(SKIP_SAVE_ON_EXIT_PATH, true);
        self.redrawn_preferences();

        true
    }

    pub(super) fn ran_preferences_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        match *operator {
            OperatorId::WM_SAVE_USERPREF => Some(self.saved_preferences()),
            OperatorId::WM_READ_USERPREF => Some(self.reverted_preferences()),
            OperatorId::WM_READ_FACTORY_USERPREF => Some(self.loaded_factory_preferences_of(choice)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_changed_settings_are_saved_and_never_the_window_s_own_state() {
        let mut values = default_preferences_state().window.values;

        assert!(changed_settings(&values).is_empty());

        values.insert("Preferences.view.ui_scale".to_owned(), ShownValue::Real(1.5));
        values.insert(DIRTY_PATH.to_owned(), ShownValue::Flag(true));
        values.insert("SpacePreferences.filter_text".to_owned(), ShownValue::Text("light".to_owned()));

        let changed = changed_settings(&values);

        assert_eq!(changed.keys().collect::<Vec<_>>(), vec!["Preferences.view.ui_scale"]);
    }

    #[test]
    fn the_template_only_row_is_told_from_the_plain_one() {
        let choice = OperatorChoice::parse_choice(TEMPLATE_ONLY);

        assert_eq!(choice.free_text(), Some(TEMPLATE_ONLY));
        assert_eq!(OperatorChoice::NONE.free_text(), None);
    }

    #[test]
    fn saved_preferences_read_back_as_written() {
        let directory = std::env::temp_dir().join(format!("melyth-preferences-{}", std::process::id()));
        let path = directory.join(PREFERENCES_FILE);
        let saved = SavedPreferences {
            settings: BTreeMap::from([("Preferences.view.ui_scale".to_owned(), ShownValue::Real(1.5))]),
            shortcuts: BTreeMap::from([("Window/wm.save_mainfile".to_owned(), "ctrl s".to_owned())]),
            ..SavedPreferences::default()
        };

        write_json_file(&path, &saved).expect("writes the preferences");

        assert_eq!(read_json_file::<SavedPreferences>(&path).expect("reads the preferences"), saved);

        let _ = std::fs::remove_dir_all(&directory);
    }
}
