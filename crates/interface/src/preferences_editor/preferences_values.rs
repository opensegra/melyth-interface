use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::properties_content::PropertiesContent;
use crate::panels::property_definitions::property_definition;
use crate::preferences_editor::theme_values::{WornThemeValues, is_theme_path};
use crate::region::gltf_variant_rows::GLTF_ADD_ON_ROOT;
use crate::region::live_property::LiveProperty;

const OWNER_ROOTS: [(&str, &str); 19] = [
    ("Preferences", "Preferences"),
    ("PreferencesView", "Preferences.view"),
    ("PreferencesEdit", "Preferences.edit"),
    ("PreferencesInput", "Preferences.inputs"),
    ("PreferencesKeymap", "Preferences.keymap"),
    ("PreferencesFilePaths", "Preferences.filepaths"),
    ("PreferencesAssetLibraries", "Preferences.asset_libraries"),
    ("PreferencesExtensions", "Preferences.extensions"),
    ("PreferencesSystem", "Preferences.system"),
    ("PreferencesApps", "Preferences.apps"),
    ("PreferencesExperimental", "Preferences.experimental"),
    ("WalkNavigation", "Preferences.inputs.walk_navigation"),
    ("SpacePreferences", "SpacePreferences"),
    ("KeyMap", "KeyMap"),
    ("WindowManager", "WindowManager"),
    ("CyclesPreferences", "CyclesPreferences"),
    ("CyclesDeviceSettings", "CyclesDeviceSettings"),
    ("Theme", "Theme"),
    ("AddonPreferences", GLTF_ADD_ON_ROOT),
];

pub fn preferences_content() -> PropertiesContent {
    PropertiesContent {
        owner_roots: OWNER_ROOTS.iter().map(|(owner, root)| ((*owner).to_owned(), (*root).to_owned())).collect(),
        ..PropertiesContent::default()
    }
}

pub fn rooted_preference_path(path: &str) -> String {
    let Some((owner, identifier)) = path.split_once('.') else { return path.to_owned() };

    match OWNER_ROOTS.iter().find(|(held, _)| *held == owner) {
        Some((_, root)) => format!("{root}.{identifier}"),
        None => path.to_owned(),
    }
}

pub fn definition_path_of(rooted: &str) -> String {
    let owned = OWNER_ROOTS.iter().find_map(|(owner, root)| {
        let identifier = rooted.strip_prefix(*root)?.strip_prefix('.')?;

        (!identifier.contains('.')).then(|| format!("{owner}.{identifier}"))
    });

    owned.unwrap_or_else(|| rooted.to_owned())
}

pub fn preference_value(path: &str, values: &HashMap<String, ShownValue>) -> ShownValue {
    let rooted = rooted_preference_path(path);
    let default = property_definition(&definition_path_of(&rooted)).map(|definition| definition.default.clone());
    let held = values.get(&rooted).or_else(|| values.get(path));

    match (held, default) {
        (Some(ShownValue::Text(text)), Some(ShownValue::Choice(_))) => ShownValue::Choice(text.clone()),
        (Some(held), _) => held.clone(),
        (None, Some(default)) => default,
        (None, None) => ShownValue::Missing,
    }
}

pub fn live_preferences_of(paths: &[String], values: &HashMap<String, ShownValue>) -> HashMap<String, LiveProperty> {
    let shows_theme = paths.iter().any(|path| is_theme_path(path));
    let mut theme = if shows_theme { WornThemeValues::of_store() } else { None };

    paths
        .iter()
        .map(|path| {
            let worn = theme.as_mut().and_then(|theme| theme.live_property(path));
            let live = worn.unwrap_or_else(|| LiveProperty {
                value: preference_value(path, values),
                control: None,
                settable: true,
                arrives: None,
            });

            (path.clone(), live)
        })
        .collect()
}
