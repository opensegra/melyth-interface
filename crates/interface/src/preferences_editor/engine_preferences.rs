use std::collections::HashMap;

use melyth_action_values::document::file_path_preferences::FilePathPreferences;
use melyth_action_values::document::history_execute::UndoLimits;
use melyth_action_values::document::save_preferences::SavePreferences;
use melyth_action_values::document::system_preferences::SystemPreferences;
use melyth_action_values::rigging::preferences::animation::AnimationPreferences;
use melyth_action_values::rigging::preferences::editing::EditingPreferences;
use melyth_action_values::rigging::preferences::viewport::ViewportPreferences;
use melyth_action_values::rigging::studio_light_library::StudioLightSettings;
use melyth_action_values::text_buffer::text_editor_space::TextEditorSpace;
use melyth_actions::actions_text::text_action::TextAction;
use melyth_actions::actions_text::text_editor_settings::TextEditorSettingsChange;
use melyth_actions::data::FileAction;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::preferences_editor::preferences_values::rooted_preference_path;

type EngineField = (&'static str, &'static str);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreferenceGroup {
    Editing,
    Animation,
    Viewport,
    System,
    FilePaths,
    Save,
    Undo,
    Text,
    SolidLights,
}

const AUTO_CLOSE_PATH: &str = "PreferencesEdit.use_text_edit_auto_close";
const LIGHT_EDITING_PATH: &str = "PreferencesSystem.use_studio_light_edit";
const KEY_CHANNELS_PATH: &str = "PreferencesEdit.key_insert_channels";
const CHANNEL_SEPARATOR: char = '|';

static KEY_CHANNELS: [EngineField; 5] = [
    ("CUSTOM_PROPS", "key_channels.custom_properties"),
    ("LOCATION", "key_channels.location"),
    ("ROTATE_MODE", "key_channels.rotation_mode"),
    ("ROTATION", "key_channels.rotation"),
    ("SCALE", "key_channels.scale"),
];

static ENGINE_WORDS: [(&str, &str); 2] = [("OBDATA", "DATA"), ("CONT_ACCEL", "continuous_acceleration")];

static EDITING: [EngineField; 26] = [
    ("PreferencesEdit.use_enter_edit_mode", "enter_edit_mode"),
    ("PreferencesEdit.object_align", "new_object_align"),
    ("PreferencesEdit.collection_instance_empty_size", "collection_instance_empty_size"),
    ("PreferencesEdit.use_duplicate_mesh", "duplicate_mesh"),
    ("PreferencesEdit.use_duplicate_camera", "duplicate_camera"),
    ("PreferencesEdit.use_duplicate_light", "duplicate_light"),
    ("PreferencesEdit.use_duplicate_lightprobe", "duplicate_light_probe"),
    ("PreferencesEdit.use_duplicate_lightprobe", "duplicate_lightprobe"),
    ("PreferencesEdit.use_duplicate_curve", "duplicate_curve"),
    ("PreferencesEdit.use_duplicate_surface", "duplicate_surface"),
    ("PreferencesEdit.use_duplicate_pointcloud", "duplicate_point_cloud"),
    ("PreferencesEdit.use_duplicate_lattice", "duplicate_lattice"),
    ("PreferencesEdit.use_duplicate_metaball", "duplicate_metaball"),
    ("PreferencesEdit.use_duplicate_text", "duplicate_text"),
    ("PreferencesEdit.use_duplicate_curves", "duplicate_hair_curves"),
    ("PreferencesEdit.use_duplicate_volume", "duplicate_volume"),
    ("PreferencesEdit.use_duplicate_node_tree", "duplicate_node_tree"),
    ("PreferencesEdit.use_duplicate_material", "duplicate_material"),
    ("PreferencesEdit.use_duplicate_armature", "duplicate_armature"),
    ("PreferencesEdit.use_duplicate_grease_pencil", "duplicate_grease_pencil"),
    ("PreferencesEdit.use_duplicate_speaker", "duplicate_speaker"),
    ("PreferencesEdit.use_cursor_lock_adjust", "cursor_lock_adjust"),
    ("PreferencesEdit.node_use_insert_offset", "node_insert_offset"),
    ("PreferencesEdit.node_margin", "node_margin"),
    ("PreferencesEdit.material_link", "material_link"),
    ("PreferencesEdit.grease_pencil_default_color", "annotation_color"),
];

static ANIMATION: [EngineField; 12] = [
    ("PreferencesEdit.use_negative_frames", "allow_negative_frames"),
    ("PreferencesEdit.use_visual_keying", "visual_keying"),
    ("PreferencesEdit.use_keyframe_insert_needed", "only_insert_needed"),
    ("PreferencesEdit.use_auto_keying", "auto_keying"),
    ("PreferencesEdit.use_keyframe_insert_available", "auto_keying_only_available"),
    ("PreferencesEdit.use_auto_keyframe_insert_needed", "auto_keying_only_needed"),
    ("PreferencesEdit.use_insertkey_xyz_to_rgb", "xyz_to_rgb"),
    ("PreferencesEdit.use_anim_channel_group_colors", "channel_group_colors"),
    ("PreferencesEdit.fcurve_new_auto_smoothing", "new_smoothing"),
    ("PreferencesEdit.keyframe_new_interpolation_type", "new_interpolation"),
    ("PreferencesEdit.keyframe_new_handle_type", "new_handles"),
    ("PreferencesEdit.use_duplicate_action", "duplicate_action"),
];

static VIEWPORT: [EngineField; 14] = [
    ("PreferencesView.gizmo_size", "gizmo_size"),
    ("PreferencesView.lookdev_sphere_size", "lookdev_sphere_size"),
    ("PreferencesView.use_fresnel_edit", "use_fresnel_edit"),
    ("PreferencesView.show_developer_ui", "show_developer_ui"),
    ("PreferencesView.use_filter_brushes_by_tool", "use_filter_brushes_by_tool"),
    ("PreferencesExperimental.use_viewport_debug", "use_viewport_debug"),
    ("PreferencesExperimental.use_collection_importer", "use_collection_importer"),
    ("PreferencesSystem.viewport_aa", "viewport_aa"),
    ("PreferencesSystem.use_overlay_smooth_wire", "use_overlay_smooth_wire"),
    ("PreferencesSystem.use_edit_mode_smooth_wire", "use_edit_mode_smooth_wire"),
    ("PreferencesSystem.gl_texture_limit", "gl_texture_limit"),
    ("PreferencesSystem.anisotropic_filter", "anisotropic_filter"),
    ("PreferencesSystem.gl_clip_alpha", "gl_clip_alpha"),
    ("PreferencesSystem.use_gpu_subdivision", "use_gpu_subdivision"),
];

static SYSTEM: [EngineField; 5] = [
    ("PreferencesSystem.geometry_nodes_stack_limit", "geometry_nodes_stack_limit"),
    ("PreferencesSystem.texture_time_out", "texture_time_out"),
    ("PreferencesSystem.texture_collection_rate", "texture_collection_rate"),
    ("PreferencesSystem.vbo_time_out", "vbo_time_out"),
    ("PreferencesSystem.vbo_collection_rate", "vbo_collection_rate"),
];

static FILE_PATHS: [EngineField; 3] = [
    ("PreferencesFilePaths.render_cache_directory", "render_cache"),
    ("PreferencesFilePaths.render_output_directory", "render_output"),
    ("PreferencesFilePaths.temporary_directory", "temporary_files"),
];

static SAVE: [EngineField; 3] = [
    ("PreferencesFilePaths.save_version", "versions"),
    ("PreferencesFilePaths.use_file_compression", "compress"),
    ("PreferencesFilePaths.use_relative_paths", "relative_paths"),
];

static UNDO: [EngineField; 3] = [
    ("PreferencesEdit.undo_steps", "steps"),
    ("PreferencesEdit.undo_memory_limit", "memory_megabytes"),
    ("PreferencesEdit.use_global_undo", "global"),
];

static TEXT: [EngineField; 1] = [(AUTO_CLOSE_PATH, "auto_close")];

static SOLID_LIGHTS: [EngineField; 21] = [
    ("PreferencesSystem.light_ambient", "ambient"),
    ("Preferences.system.solid_lights[0].use", "lamps.0.used"),
    ("Preferences.system.solid_lights[0].smooth", "lamps.0.smooth"),
    ("Preferences.system.solid_lights[0].diffuse_color", "lamps.0.diffuse"),
    ("Preferences.system.solid_lights[0].specular_color", "lamps.0.specular"),
    ("Preferences.system.solid_lights[0].direction", "lamps.0.direction"),
    ("Preferences.system.solid_lights[1].use", "lamps.1.used"),
    ("Preferences.system.solid_lights[1].smooth", "lamps.1.smooth"),
    ("Preferences.system.solid_lights[1].diffuse_color", "lamps.1.diffuse"),
    ("Preferences.system.solid_lights[1].specular_color", "lamps.1.specular"),
    ("Preferences.system.solid_lights[1].direction", "lamps.1.direction"),
    ("Preferences.system.solid_lights[2].use", "lamps.2.used"),
    ("Preferences.system.solid_lights[2].smooth", "lamps.2.smooth"),
    ("Preferences.system.solid_lights[2].diffuse_color", "lamps.2.diffuse"),
    ("Preferences.system.solid_lights[2].specular_color", "lamps.2.specular"),
    ("Preferences.system.solid_lights[2].direction", "lamps.2.direction"),
    ("Preferences.system.solid_lights[3].use", "lamps.3.used"),
    ("Preferences.system.solid_lights[3].smooth", "lamps.3.smooth"),
    ("Preferences.system.solid_lights[3].diffuse_color", "lamps.3.diffuse"),
    ("Preferences.system.solid_lights[3].specular_color", "lamps.3.specular"),
    ("Preferences.system.solid_lights[3].direction", "lamps.3.direction"),
];

impl PreferenceGroup {
    pub const ALL: [PreferenceGroup; 9] = [
        PreferenceGroup::Editing,
        PreferenceGroup::Animation,
        PreferenceGroup::Viewport,
        PreferenceGroup::System,
        PreferenceGroup::FilePaths,
        PreferenceGroup::Save,
        PreferenceGroup::Undo,
        PreferenceGroup::Text,
        PreferenceGroup::SolidLights,
    ];

    fn fields(self) -> &'static [EngineField] {
        match self {
            PreferenceGroup::Editing => &EDITING,
            PreferenceGroup::Animation => &ANIMATION,
            PreferenceGroup::Viewport => &VIEWPORT,
            PreferenceGroup::System => &SYSTEM,
            PreferenceGroup::FilePaths => &FILE_PATHS,
            PreferenceGroup::Save => &SAVE,
            PreferenceGroup::Undo => &UNDO,
            PreferenceGroup::Text => &TEXT,
            PreferenceGroup::SolidLights => &SOLID_LIGHTS,
        }
    }

    fn holds(self, rooted: &str) -> bool {
        let keys_channels = self == PreferenceGroup::Animation && rooted_preference_path(KEY_CHANNELS_PATH) == rooted;

        let edits_lights = self == PreferenceGroup::SolidLights && rooted_preference_path(LIGHT_EDITING_PATH) == rooted;

        keys_channels || edits_lights || self.fields().iter().any(|(path, _)| rooted_preference_path(path) == rooted)
    }

    pub fn changed_by<'path>(paths: impl IntoIterator<Item = &'path str>) -> Vec<PreferenceGroup> {
        let rooted: Vec<String> = paths.into_iter().map(rooted_preference_path).collect();

        Self::ALL.into_iter().filter(|group| rooted.iter().any(|path| group.holds(path))).collect()
    }

    pub fn action(self, values: &HashMap<String, ShownValue>) -> Action {
        match self {
            PreferenceGroup::Editing => {
                Action::Interface(InterfaceAction::SetEditingPreferences { preferences: self.overlaid(values) })
            }
            PreferenceGroup::Animation => {
                let mut preferences: AnimationPreferences = self.overlaid(values);

                adopt_key_channels(&mut preferences, values);

                Action::Interface(InterfaceAction::SetAnimationPreferences { preferences })
            }
            PreferenceGroup::Viewport => {
                Action::Interface(InterfaceAction::SetViewportPreferences { preferences: self.overlaid(values) })
            }
            PreferenceGroup::System => {
                Action::Interface(InterfaceAction::SetSystemPreferences { preferences: self.overlaid(values) })
            }
            PreferenceGroup::FilePaths => {
                Action::Interface(InterfaceAction::SetFilePathPreferences { preferences: self.overlaid(values) })
            }
            PreferenceGroup::Save => {
                Action::File(FileAction::SetSavePreferences { preferences: self.overlaid(values) })
            }
            PreferenceGroup::Undo => {
                Action::Interface(InterfaceAction::SetUndoLimits { limits: self.overlaid(values) })
            }
            PreferenceGroup::Text => Action::Text(TextAction::EditorSet {
                settings: TextEditorSettingsChange {
                    auto_close: Some(closes_pairs(values)),
                    ..TextEditorSettingsChange::default()
                },
            }),
            PreferenceGroup::SolidLights => Action::Interface(InterfaceAction::SetSolidLights {
                light: self.overlaid_on(StudioLightSettings::PREFERENCES_DEFAULT, values),
                editing: values.get(&rooted_preference_path(LIGHT_EDITING_PATH)) == Some(&ShownValue::Flag(true)),
            }),
        }
    }

    fn overlaid<Preferences: FieldReflect + Default>(self, values: &HashMap<String, ShownValue>) -> Preferences {
        self.overlaid_on(Preferences::default(), values)
    }

    fn overlaid_on<Preferences: FieldReflect>(
        self,
        mut preferences: Preferences,
        values: &HashMap<String, ShownValue>,
    ) -> Preferences {
        for (path, field) in self.fields() {
            if let Some(held) = values.get(&rooted_preference_path(path)) {
                adopt_field(&mut preferences, field, held);
            }
        }

        preferences
    }

    fn standard_values<Preferences: FieldReflect + Default>(self, values: &mut HashMap<String, ShownValue>) {
        self.insert_fields(&Preferences::default(), values);
    }

    fn insert_fields(self, preferences: &impl FieldReflect, values: &mut HashMap<String, ShownValue>) {
        for (path, field) in self.fields() {
            if let Some(standard) = preferences.field(field) {
                values.insert(rooted_preference_path(path), preference_shown(standard));
            }
        }
    }
}

fn closes_pairs(values: &HashMap<String, ShownValue>) -> bool {
    match values.get(&rooted_preference_path(AUTO_CLOSE_PATH)) {
        Some(ShownValue::Flag(closes)) => *closes,
        _ => TextEditorSpace::default().auto_close,
    }
}

fn adopt_field(preferences: &mut impl FieldReflect, field: &str, held: &ShownValue) -> bool {
    match (preferences.field(field), held) {
        (Some(ShownValue::Whole(_)), ShownValue::Real(real)) => {
            preferences.set_field(field, &ShownValue::Whole(real.round() as i64))
        }
        (Some(ShownValue::Real(_)), ShownValue::Whole(whole)) => {
            preferences.set_field(field, &ShownValue::Real(*whole as f64))
        }
        (Some(ShownValue::Choice(_)), ShownValue::Choice(word) | ShownValue::Text(word)) => {
            let renamed = ENGINE_WORDS.iter().find(|(shown, _)| shown == word).map(|(_, named)| (*named).to_owned());

            renamed
                .into_iter()
                .chain([word.clone(), word.to_lowercase()])
                .any(|named| preferences.set_field(field, &ShownValue::Choice(named)))
        }
        _ => preferences.set_field(field, held),
    }
}

fn adopt_key_channels(preferences: &mut AnimationPreferences, values: &HashMap<String, ShownValue>) {
    let Some(ShownValue::Text(named) | ShownValue::Choice(named)) =
        values.get(&rooted_preference_path(KEY_CHANNELS_PATH))
    else {
        return;
    };

    for (channel, field) in &KEY_CHANNELS {
        let keyed = named.split(CHANNEL_SEPARATOR).any(|held| held == *channel);

        preferences.set_field(field, &ShownValue::Flag(keyed));
    }
}

fn preference_shown(standard: ShownValue) -> ShownValue {
    let ShownValue::Choice(word) = standard else { return standard };
    let renamed = ENGINE_WORDS.iter().find(|(_, named)| *named == word).map(|(shown, _)| (*shown).to_owned());

    ShownValue::Text(renamed.unwrap_or_else(|| word.to_uppercase()))
}

pub fn solid_light_values(light: &StudioLightSettings) -> HashMap<String, ShownValue> {
    let mut values = HashMap::new();

    PreferenceGroup::SolidLights.insert_fields(light, &mut values);

    values
}

pub fn engine_standard_preferences() -> HashMap<String, ShownValue> {
    let mut values = HashMap::new();

    PreferenceGroup::Editing.standard_values::<EditingPreferences>(&mut values);
    PreferenceGroup::Animation.standard_values::<AnimationPreferences>(&mut values);
    PreferenceGroup::Viewport.standard_values::<ViewportPreferences>(&mut values);
    PreferenceGroup::System.standard_values::<SystemPreferences>(&mut values);
    PreferenceGroup::FilePaths.standard_values::<FilePathPreferences>(&mut values);
    PreferenceGroup::Save.standard_values::<SavePreferences>(&mut values);
    PreferenceGroup::Undo.standard_values::<UndoLimits>(&mut values);
    values.insert(rooted_preference_path(AUTO_CLOSE_PATH), ShownValue::Flag(TextEditorSpace::default().auto_close));
    values.extend(solid_light_values(&StudioLightSettings::PREFERENCES_DEFAULT));
    values.insert(rooted_preference_path(LIGHT_EDITING_PATH), ShownValue::Flag(false));

    values
}

#[cfg(test)]
#[path = "engine_preferences_tests.rs"]
mod engine_preferences_tests;
