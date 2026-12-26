use super::*;
use crate::panels::property_definitions::property_definition;

fn held(path: &str, shown: ShownValue) -> HashMap<String, ShownValue> {
    HashMap::from([(rooted_preference_path(path), shown)])
}

#[test]
fn every_mapped_preference_is_recorded_and_names_a_field_of_the_engine() {
    let standard = engine_standard_preferences();

    for group in PreferenceGroup::ALL {
        for (path, field) in group.fields() {
            assert!(property_definition(path).is_some(), "{path} is recorded");
            assert!(standard.contains_key(&rooted_preference_path(path)), "{field} is a field of {group:?}");
        }
    }
}

#[test]
fn the_shown_standards_give_back_the_engine_s_own() {
    let standard = engine_standard_preferences();

    for group in PreferenceGroup::ALL {
        assert_eq!(group.action(&standard), group.action(&HashMap::new()), "{group:?}");
    }
}

#[test]
fn a_changed_setting_reaches_only_its_own_group() {
    let path = rooted_preference_path("PreferencesEdit.undo_steps");

    assert_eq!(PreferenceGroup::changed_by([path.as_str()]), vec![PreferenceGroup::Undo]);
    assert_eq!(
        PreferenceGroup::Undo.action(&held("PreferencesEdit.undo_steps", ShownValue::Real(64.0))),
        Action::Interface(InterfaceAction::SetUndoLimits { limits: UndoLimits { steps: 64, ..UndoLimits::default() } })
    );
}

#[test]
fn the_named_channels_are_the_ones_keyed() {
    let values = held(KEY_CHANNELS_PATH, ShownValue::Text("LOCATION|SCALE".to_owned()));
    let Action::Interface(InterfaceAction::SetAnimationPreferences { preferences }) =
        PreferenceGroup::Animation.action(&values)
    else {
        panic!("the animation group sets the animation preferences");
    };

    assert!(preferences.key_channels.location && preferences.key_channels.scale);
    assert!(!preferences.key_channels.rotation && !preferences.key_channels.custom_properties);
}

#[test]
fn closing_pairs_is_sent_to_the_text_editor() {
    let settings = TextEditorSettingsChange { auto_close: Some(true), ..TextEditorSettingsChange::default() };

    assert_eq!(PreferenceGroup::changed_by([AUTO_CLOSE_PATH]), vec![PreferenceGroup::Text]);
    assert_eq!(
        PreferenceGroup::Text.action(&held(AUTO_CLOSE_PATH, ShownValue::Flag(true))),
        Action::Text(TextAction::EditorSet { settings })
    );
}

#[test]
fn viewport_debug_and_developer_extras_are_sent_with_the_viewport_preferences() {
    let path = rooted_preference_path("PreferencesExperimental.use_viewport_debug");
    let values = HashMap::from([
        (path.clone(), ShownValue::Flag(true)),
        (rooted_preference_path("PreferencesView.show_developer_ui"), ShownValue::Flag(true)),
    ]);
    let preferences =
        ViewportPreferences { show_developer_ui: true, use_viewport_debug: true, ..ViewportPreferences::default() };

    assert_eq!(PreferenceGroup::changed_by([path.as_str()]), vec![PreferenceGroup::Viewport]);
    assert_eq!(
        PreferenceGroup::Viewport.action(&values),
        Action::Interface(InterfaceAction::SetViewportPreferences { preferences })
    );
}

#[test]
fn a_changed_lamp_keeps_the_rest_of_the_preferences_light() {
    let path = "Preferences.system.solid_lights[1].diffuse_color";
    let values = HashMap::from([
        (path.to_owned(), ShownValue::Reals(vec![1.0, 0.5, 0.25])),
        (rooted_preference_path(LIGHT_EDITING_PATH), ShownValue::Flag(true)),
    ]);
    let mut light = StudioLightSettings::PREFERENCES_DEFAULT;

    light.lamps[1].diffuse = [1.0, 0.5, 0.25];

    assert_eq!(PreferenceGroup::changed_by([path]), vec![PreferenceGroup::SolidLights]);
    assert_eq!(
        PreferenceGroup::SolidLights.action(&values),
        Action::Interface(InterfaceAction::SetSolidLights { light, editing: true })
    );
    assert_eq!(solid_light_values(&light).get(path), values.get(path));
}
