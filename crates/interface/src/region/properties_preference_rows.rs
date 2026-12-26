use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::preferences_editor::preferences_values::live_preferences_of;
use crate::region::live_property::LiveProperty;
use crate::region::properties_editor::PropertiesEditor;

const PREFERENCE_ROOT: &str = "Preferences.";
const SHOWN_PREFERENCES: [&str; 4] = [
    "Preferences.edit.use_auto_keyframe_insert_needed",
    "Preferences.edit.use_visual_keying",
    "Preferences.addons.io_scene_gltf2.KHR_materials_variants_ui",
    "Preferences.experimental.use_collection_importer",
];

pub fn is_preference_path(path: &str) -> bool {
    path.starts_with(PREFERENCE_ROOT)
}

pub fn shown_preference_rows(values: &HashMap<String, ShownValue>) -> HashMap<String, LiveProperty> {
    live_preferences_of(&SHOWN_PREFERENCES.map(str::to_owned), values)
}

impl PropertiesEditor {
    pub fn preference_row(&self, path: &str) -> Option<LiveProperty> {
        self.preference_rows.get(path).cloned()
    }

    pub fn adopt_preferences(&mut self, values: &HashMap<String, ShownValue>) {
        let rows = shown_preference_rows(values);

        if rows == self.preference_rows {
            return;
        }

        self.preference_rows = rows.clone();

        if let Some(revision) = self.values_read_through() {
            self.adopt_changed_values(revision, rows, &[]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_preference_is_shown_and_can_be_set() {
        let path = SHOWN_PREFERENCES[1];
        let rows = shown_preference_rows(&HashMap::from([(path.to_owned(), ShownValue::Flag(true))]));

        assert_eq!(rows[path].value, ShownValue::Flag(true));
        assert!(rows[path].settable);
        assert!(rows.keys().all(|shown| is_preference_path(shown)));
        assert!(!is_preference_path("scene.keying_sets.active"));
    }
}
