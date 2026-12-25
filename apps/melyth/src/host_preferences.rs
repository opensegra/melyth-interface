use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use melyth_interface::screen::screen_command_outcome::PreferenceSet;

use melyth_interface::app_windows::preferences_pages::{
    addons_page, animation_page, drivers_page, editing_page, file_paths_page, general_page, get_extensions_page,
    host_ranges::{MAXIMUM_SUFFIX, MINIMUM_SUFFIX},
    input_page, interface_page, keymap_page,
    listed_choices::choices_list_name,
    navigation_page, ndof_page, save_and_load_page, system_page, themes_page, viewport_page,
};

use melyth_interface::preferences_editor::engine_preferences::engine_standard_preferences;
use melyth_render_core::interface_icons::icon_set::{drawn_icon_set, icon_sets};
use melyth_render_core::interface_icons::interface_icons_error::InterfaceIconsError;

use crate::interface_style::InterfaceStyle;

pub struct PreferencesState {
    pub window: AppWindowSnapshot,
}

impl PreferencesState {
    pub fn snapshot(&self) -> AppWindowSnapshot {
        self.window.clone()
    }

    pub fn apply_set(&mut self, entry: &PreferenceSet) -> bool {
        let stored = match &entry.value {
            ShownValue::Choice(text) => ShownValue::Text(text.clone()),
            other => other.clone(),
        };

        self.window.values.insert(entry.path.clone(), stored);

        true
    }

    pub fn show_interface_choice(&mut self, style: InterfaceStyle) -> Result<(), InterfaceIconsError> {
        let styles = InterfaceStyle::ALL.map(|listed| (listed.id(), listed.title()));
        let icon_sets = icon_sets()?;
        let listed: Vec<(&str, &str)> =
            icon_sets.iter().map(|icons| (icons.id.as_str(), icons.title.as_str())).collect();

        self.set_choices(interface_page::INTERFACE_STYLE_PATH, &styles);
        self.set_choices(interface_page::ICON_SET_PATH, &listed);
        self.set_text_value(interface_page::INTERFACE_STYLE_PATH, style.id());
        self.set_text_value(interface_page::ICON_SET_PATH, &drawn_icon_set()?.id);

        Ok(())
    }

    fn set_flag(&mut self, path: &str, flag: bool) {
        self.window.values.insert(path.to_owned(), ShownValue::Flag(flag));
    }

    fn set_number(&mut self, path: &str, number: f64) {
        self.window.values.insert(path.to_owned(), ShownValue::Real(number));
    }

    fn set_text_value(&mut self, path: &str, text: &str) {
        self.window.values.insert(path.to_owned(), ShownValue::Text(text.to_owned()));
    }

    fn set_text(&mut self, path: &str, text: &str) {
        self.window.texts.insert(path.to_owned(), text.to_owned());
    }

    fn set_choices(&mut self, path: &str, options: &[(&str, &str)]) {
        let entries = options
            .iter()
            .map(|(id, label)| ListedEntry {
                id: (*id).to_owned(),
                label: (*label).to_owned(),
                detail: String::new(),
                enabled: true,
                picture: 0,
            })
            .collect();

        self.window.lists.insert(choices_list_name(path), entries);

        if let Some((first_id, _)) = options.first()
            && !self.window.values.contains_key(path)
        {
            self.set_text_value(path, first_id);
        }
    }

    fn set_range(&mut self, path: &str, min: f64, max: f64, default: f64) {
        self.set_number(&format!("{path}{MINIMUM_SUFFIX}"), min);
        self.set_number(&format!("{path}{MAXIMUM_SUFFIX}"), max);

        if !self.window.values.contains_key(path) {
            self.set_number(path, default);
        }
    }

    fn set_empty_list(&mut self, name: &str) {
        self.window.lists.insert(name.to_owned(), Vec::new().into());
    }
}

pub fn default_preferences_state() -> PreferencesState {
    let mut state = PreferencesState { window: AppWindowSnapshot::default() };

    state.set_flag("preferences.auto_save", true);
    state.set_flag("preferences.changed", false);
    state.set_flag(general_page::SHOW_MELYTH_TOOLS_PATH, false);
    state.set_flag(general_page::CONTROL_ENABLED_PATH, true);
    state.set_flag(general_page::CLIENTS_EDIT_PATH, true);
    state.set_flag(general_page::CLIENTS_RENDER_PATH, true);
    state.set_flag(general_page::CLIENTS_FILES_PATH, true);
    state.set_number(general_page::COMMANDS_PER_MINUTE_PATH, 120.0);
    state.set_number(general_page::RENDER_MINUTES_PATH, 10.0);
    state.set_text(general_page::CLIENTS_CONNECTED_TEXT, "0 clients connected");
    state.set_text(general_page::SOCKET_TEXT, "/tmp/mk-rust-host/control.sock");
    state.set_text(general_page::TOKEN_NOTE_TEXT, "Local socket access enabled");

    state.set_flag(interface_page::SPLASH_SCREEN_PATH, true);
    state.set_flag(interface_page::DEVELOPER_EXTRAS_PATH, false);
    state.set_flag(interface_page::USER_TOOLTIPS_PATH, true);
    state.set_flag(interface_page::OPERATOR_TOOLTIPS_PATH, true);
    state.set_flag(interface_page::CYCLES_DEBUG_PATH, false);
    state.set_flag(interface_page::SORT_BY_RECENT_PATH, true);
    state.set_flag(interface_page::SHOW_HIDDEN_PATH, false);
    state.set_flag(interface_page::REGION_OVERLAP_PATH, true);
    state.set_flag(interface_page::CORNER_HANDLES_PATH, true);
    state.set_flag(interface_page::NUMBER_ARROWS_PATH, true);
    state.set_flag(interface_page::NAVIGATION_CONTROLS_PATH, true);
    state.set_number(interface_page::BORDER_WIDTH_PATH, 1.0);
    state.set_flag(interface_page::OPEN_ON_HOVER_PATH, false);
    state.set_flag(interface_page::CLOSE_ON_LEAVE_PATH, false);
    state.set_number(interface_page::TOP_LEVEL_DELAY_PATH, 5.0);
    state.set_number(interface_page::PIE_ANIMATION_PATH, 6.0);
    state.set_number(interface_page::PIE_TAP_PATH, 20.0);
    state.set_number(interface_page::PIE_RECENTRE_PATH, 0.0);
    state.set_number(interface_page::PIE_RADIUS_PATH, 100.0);
    state.set_number(interface_page::PIE_THRESHOLD_PATH, 12.0);
    state.set_number(interface_page::PIE_CONFIRM_PATH, 0.0);

    state.set_flag(viewport_page::OBJECT_INFO_PATH, true);
    state.set_flag(viewport_page::VIEW_NAME_PATH, true);
    state.set_flag(viewport_page::SHOWS_PLAYBACK_FPS_PATH, true);
    state.set_flag(viewport_page::SHOWS_SIMPLE_AXES_PATH, false);
    state.set_flag(viewport_page::SHOWS_NAVIGATION_GIZMO_PATH, true);
    state.set_flag(viewport_page::EDIT_MODE_SMOOTH_WIRE_PATH, true);
    state.set_flag(viewport_page::OVERLAY_SMOOTH_WIRE_PATH, true);
    state.set_text_value(viewport_page::ANISOTROPIC_FILTER_PATH, "FILTER_8");

    state.set_flag(editing_page::SURFACE_PROJECT_PATH, false);
    state.set_flag(editing_page::ENTER_EDIT_MODE_PATH, false);
    state.set_flag(editing_page::LOCK_ADJUST_PATH, false);

    state.set_number(animation_page::GRID_SPACING_PATH, 45.0);
    state.set_flag(animation_page::ALLOW_NEGATIVE_FRAMES_PATH, true);
    state.set_flag(animation_page::KEY_LOCATION_PATH, true);
    state.set_flag(animation_page::KEY_ROTATION_PATH, true);
    state.set_flag(animation_page::KEY_SCALE_PATH, true);
    state.set_flag(animation_page::VISUAL_KEYING_PATH, false);
    state.set_flag(animation_page::AUTO_KEYING_PATH, false);
    state.set_flag(animation_page::XYZ_TO_RGB_PATH, true);
    state.set_flag(animation_page::CHANNEL_GROUP_COLOURS_PATH, true);
    state.set_flag(animation_page::HIGH_QUALITY_CURVES_PATH, true);

    state.set_flag(input_page::EMULATES_THREE_BUTTONS_PATH, false);
    state.set_text_value(input_page::EMULATION_MODIFIER_PATH, input_page::OPTION_MODIFIER);
    state.set_flag(input_page::CONTINUOUS_GRAB_PATH, true);
    state.set_flag(input_page::RELEASE_CONFIRMS_PATH, false);
    state.set_number(input_page::MOUSE_DRAG_THRESHOLD_PATH, 3.0);
    state.set_number(input_page::TABLET_DRAG_THRESHOLD_PATH, 10.0);
    state.set_number(input_page::MOVE_THRESHOLD_PATH, 10.0);
    state.set_number(input_page::DOUBLE_CLICK_PATH, 350.0);

    state.set_text_value(navigation_page::ORBIT_METHOD_PATH, navigation_page::TURNTABLE);
    state.set_flag(navigation_page::AUTO_PERSPECTIVE_PATH, true);
    state.set_flag(navigation_page::AUTO_DEPTH_PATH, false);
    state.set_text_value(navigation_page::ZOOM_AXIS_PATH, navigation_page::VERTICAL);
    state.set_flag(navigation_page::ZOOM_TO_MOUSE_PATH, false);
    state.set_flag(navigation_page::INVERT_WHEEL_ZOOM_PATH, false);
    state.set_number(navigation_page::SMOOTH_VIEW_PATH, 200.0);
    state.set_number(navigation_page::ROTATION_ANGLE_PATH, 15.0);

    state.set_number(system_page::UNDO_STEPS_PATH, 32.0);
    state.set_number(system_page::UNDO_MEMORY_LIMIT_PATH, 0.0);
    state.set_flag(system_page::GLOBAL_UNDO_PATH, true);
    state.set_number(system_page::TEXTURE_TIME_OUT_PATH, 120.0);
    state.set_number(system_page::TEXTURE_COLLECTION_RATE_PATH, 60.0);
    state.set_number(system_page::VBO_TIME_OUT_PATH, 120.0);
    state.set_number(system_page::VBO_COLLECTION_RATE_PATH, 60.0);
    state.set_number(system_page::STACK_LIMIT_PATH, 100.0);
    state.set_text_value(system_page::MEDIA_BACKEND_PATH, "NATIVE");

    state.set_flag(save_and_load_page::RELATIVE_PATHS_PATH, true);
    state.set_flag(save_and_load_page::COMPRESS_FILE_PATH, false);
    state.set_flag(save_and_load_page::LOAD_UI_PATH, true);
    state.set_flag(save_and_load_page::AUTO_SAVES_PATH, true);
    state.set_number(save_and_load_page::AUTO_SAVE_MINUTES_PATH, 2.0);
    state.set_flag(save_and_load_page::SHOWS_HIDDEN_PATH, false);
    state.set_flag(save_and_load_page::FILTERS_FILES_PATH, true);

    state.set_text_value(keymap_page::SEARCH_BY_PATH, "NAME");
    state.set_flag(keymap_page::FILTERING_PATH, false);
    state.set_flag(keymap_page::HAS_OVERRIDES_PATH, false);
    state.set_flag(keymap_page::SHOWS_PREFERENCES_PATH, true);

    state.set_flag(addons_page::OFFICIAL_SUPPORT_PATH, true);
    state.set_flag(addons_page::COMMUNITY_SUPPORT_PATH, true);
    state.set_flag(addons_page::TESTING_SUPPORT_PATH, false);
    state.set_flag(addons_page::ENABLED_ONLY_PATH, false);
    state.set_flag(addons_page::PYTHON_MISSING_PATH, false);
    state.set_flag(get_extensions_page::USE_FILTER_PATH, false);

    state.set_empty_list(drivers_page::DRIVERS_LIST);
    state.set_empty_list(addons_page::ADDONS_LIST);
    state.set_empty_list(keymap_page::SECTIONS_LIST);
    state.set_empty_list(keymap_page::PREFERENCES_LIST);
    state.set_empty_list(keymap_page::ARRIVING_PREFERENCES_LIST);

    state.set_choices(interface_page::COLOUR_PICKER_PATH, &interface_page::COLOUR_PICKERS);
    state.set_choices(interface_page::HEADER_POSITION_PATH, &interface_page::HEADER_POSITIONS);
    state.set_choices(interface_page::FACTOR_DISPLAY_PATH, &interface_page::FACTOR_DISPLAYS);
    state.set_choices(
        interface_page::RENDER_IN_PATH,
        &[
            ("WINDOW", "New Window"),
            ("AREA", "Image Editor"),
            ("FULLSCREEN", "Maximized Area"),
            ("NONE", "Keep User Interface"),
        ],
    );
    state.set_choices(
        interface_page::LANGUAGE_PATH,
        &[("DEFAULT", "Automatic (Automatic)"), ("en_US", "English (English)")],
    );
    state.set_choices(interface_page::DATE_FORMAT_PATH, &[("DEFAULT", "Automatic"), ("ISO", "ISO 8601 (YYYY-MM-DD)")]);
    state.set_choices(
        interface_page::TIME_FORMAT_PATH,
        &[("DEFAULT", "Automatic"), ("24H", "24-hour"), ("12H", "12-hour")],
    );
    state.set_choices(
        themes_page::THEME_PRESET_PATH,
        &[("MELYTH_DARK", "Melyth Dark"), ("MELYTH_LIGHT", "Melyth Light")],
    );
    state.set_choices(themes_page::THEME_PATH, &[("DARK", "Dark"), ("LIGHT", "Light")]);
    state.set_choices(
        viewport_page::AXES_TYPE_PATH,
        &[("INTERACTIVE", "Interactive Navigation"), ("SIMPLE", "Simple Axis"), ("OFF", "Off")],
    );
    state.set_choices(
        viewport_page::ANTI_ALIASING_PATH,
        &[
            ("OFF", "Off"),
            ("FXAA", "Single Pass Anti-Aliasing"),
            ("5", "5 Samples"),
            ("8", "8 Samples"),
            ("16", "16 Samples"),
            ("32", "32 Samples"),
        ],
    );
    state.set_choices(
        viewport_page::TEXTURE_LIMIT_PATH,
        &[
            ("OFF", "Off"),
            ("128", "128"),
            ("256", "256"),
            ("512", "512"),
            ("1024", "1024"),
            ("2048", "2048"),
            ("4096", "4096"),
            ("8192", "8192"),
        ],
    );
    state.set_choices(
        viewport_page::ANISOTROPIC_FILTER_PATH,
        &[("FILTER_0", "Off"), ("FILTER_2", "2x"), ("FILTER_4", "4x"), ("FILTER_8", "8x"), ("FILTER_16", "16x")],
    );
    state.set_choices(editing_page::MATERIAL_LINK_PATH, &[("OBDATA", "Object Data"), ("OBJECT", "Object")]);
    state.set_choices(editing_page::ALIGN_TO_PATH, &[("WORLD", "World"), ("VIEW", "View"), ("CURSOR", "3D Cursor")]);
    state.set_choices(
        animation_page::TIMECODE_STYLE_PATH,
        &[
            ("MINIMAL", "Minimal"),
            ("SMPTE", "SMPTE (Full)"),
            ("SMPTE_COMPACT", "SMPTE (Compact)"),
            ("MILLISECONDS", "Milliseconds"),
            ("SECONDS_ONLY", "Seconds Only"),
        ],
    );
    state.set_choices(
        animation_page::ZOOM_TO_FRAME_TYPE_PATH,
        &[("KEEP_RANGE", "Keep Range"), ("SECONDS", "Seconds"), ("KEYFRAMES", "Keyframes")],
    );
    state.set_choices(
        animation_page::NEW_SMOOTHING_PATH,
        &[("NONE", "None"), ("CONT_ACCEL", "Continuous Acceleration"), ("AUTO", "Auto")],
    );
    state.set_choices(
        animation_page::NEW_INTERPOLATION_PATH,
        &[("BEZIER", "Bezier"), ("LINEAR", "Linear"), ("CONSTANT", "Constant")],
    );
    state.set_choices(
        animation_page::NEW_HANDLES_PATH,
        &[
            ("AUTO_CLAMPED", "Auto Clamped"),
            ("AUTO", "Automatic"),
            ("VECTOR", "Vector"),
            ("ALIGNED", "Aligned"),
            ("FREE", "Free"),
        ],
    );
    state.set_choices(
        navigation_page::ZOOM_METHOD_PATH,
        &[("CONTINUE", "Continue"), ("DOLLY", "Dolly"), ("SCALE", "Scale")],
    );
    state.set_choices(navigation_page::VIEW_NAVIGATION_PATH, &[("WALK", "Walk"), ("FLY", "Fly")]);
    state.set_choices(ndof_page::MODE_PATH, &[("FREE", "Free"), ("ORBIT", "Orbit")]);
    state.set_choices(
        save_and_load_page::SAVE_MODIFIED_IMAGES_PATH,
        &[("ASK", "Ask"), ("ALWAYS", "Always"), ("NEVER", "Never")],
    );
    state.set_choices(
        save_and_load_page::FILE_PREVIEW_PATH,
        &[("AUTO", "Auto"), ("NONE", "None"), ("SCREENSHOT", "Screenshot"), ("CAMERA", "Camera View")],
    );
    state.set_choices(
        file_paths_page::ANIMATION_PLAYER_PRESET_PATH,
        &[("INTERNAL", "Internal"), ("DJV", "DJV"), ("FRAME_Cycler", "FrameCycler"), ("CUSTOM", "Custom")],
    );
    state.set_choices(
        keymap_page::PRESET_PATH,
        &[("Blender", "Melyth"), ("Blender_27x", "Melyth 2.7x"), ("Industry_Compatible", "Industry Compatible")],
    );
    state.set_choices(addons_page::CATEGORY_FILTER_PATH, &[("All", "All")]);
    state.set_choices(
        get_extensions_page::TYPE_FILTER_PATH,
        &[("ALL", "All"), ("ADDON", "Add-ons"), ("THEME", "Themes")],
    );
    state.window.values.extend(engine_standard_preferences());
    state.set_choices(get_extensions_page::SOURCE_PATH, &[("DEFAULT", "extensions.blender.org")]);

    state.set_range(viewport_page::PLAYBACK_FPS_SAMPLES_PATH, 1.0, 50.0, 10.0);
    state.set_range(viewport_page::GIZMO_SIZE_PATH, 10.0, 200.0, 75.0);
    state.set_range(viewport_page::LOOKDEV_SPHERE_SIZE_PATH, 50.0, 400.0, 150.0);
    state.set_range(viewport_page::SIMPLE_AXES_SIZE_PATH, 10.0, 50.0, 25.0);
    state.set_range(viewport_page::SIMPLE_AXES_BRIGHTNESS_PATH, 0.0, 10.0, 8.0);
    state.set_range(viewport_page::NAVIGATE_GIZMO_SIZE_PATH, 50.0, 200.0, 80.0);
    state.set_range(navigation_page::TURNTABLE_SENSITIVITY_PATH, 0.1, 10.0, 1.0);
    state.set_range(navigation_page::TRACKBALL_SENSITIVITY_PATH, 0.1, 10.0, 1.0);
    state.set_range(navigation_page::WALK_SPEED_PATH, 0.01, 100.0, 2.5);
    state.set_range(navigation_page::SPEED_FACTOR_PATH, 0.01, 10.0, 5.0);
    state.set_range(navigation_page::VIEW_HEIGHT_PATH, 0.1, 10.0, 1.6);
    state.set_range(navigation_page::JUMP_HEIGHT_PATH, 0.1, 10.0, 0.4);
    state.set_range(ndof_page::TRANSLATION_SENSITIVITY_PATH, 0.01, 20.0, 4.0);
    state.set_range(ndof_page::ROTATION_SENSITIVITY_PATH, 0.01, 20.0, 4.0);
    state.set_range(save_and_load_page::SAVE_VERSIONS_PATH, 0.0, 32.0, 1.0);
    state.set_range(save_and_load_page::RECENT_FILES_PATH, 0.0, 30.0, 10.0);

    state
}
