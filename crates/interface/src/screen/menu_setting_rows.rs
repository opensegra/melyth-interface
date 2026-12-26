use melyth_action_values::preference_values::timeline_settings as timeline;
use melyth_action_values::rigging::animation_area::animation_area_settings::shows_cursor_key;
use melyth_action_values::rigging::animation_area::animation_view_toggles::AnimationViewToggle;
use melyth_actions::keymap::keymap_binding::KeymapPreferences;
use melyth_actions::keymap_requests::held_keymap::HeldKeymap;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::preferences_pages::interface_page::LANGUAGE_PATH;
use crate::app_windows::preferences_pages::listed_choices::choices_list_name;
use crate::data_browsers::spreadsheet_region::SpreadsheetRegion;
use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::image_editor::image_menu_item::ImageMenuItem;
use crate::layout::region_frame::RegionType;
use crate::media_editors::clip_panel_content::clip_path;
use crate::media_editors::media_area_settings::{MediaAreaFlag, MediaAreaSettings};
use crate::media_editors::media_editor_kind::MediaEditorKind;
use crate::operations::menu_setting::{MenuSetting, MenuSettingTarget};
use crate::panels::keymap_rows::KEYMAP_PREFERENCE_PREFIX;
use crate::popup::menu_list_spec::MenuRow;
use crate::popup::popup_spec::{PopupContent, PopupSpec};
use crate::preferences_editor::preferences_header::AUTO_SAVE_PATH;
use crate::preferences_editor::preferences_values::preference_value;
use crate::region::live_property_reading::live_property_of;
use crate::screen::area_family::AreaFamily;
use crate::screen::colour_space_menu::{COLOUR_SPACE_MENU, colour_space_rows};
use crate::screen::screen_area::ScreenArea;
use crate::text_editors::text_editor_region::TextEditorRegion;
use crate::text_editors::view_flag::ViewFlag;
use crate::viewport_chrome::automasking_settings::AUTOMASKING_PATH;
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::setting_path::SettingChange;
use crate::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;

const PROPERTY_PREFIX: &str = "property.";
const MOTION_MODEL_PREFIX: &str = "active.motion_model.";
const PATTERN_MATCH_PREFIX: &str = "active.pattern_match.";
const ACTIVE_TRACK: &str = "tracking.tracks.active";
const SEQUENCER_VIEW: &str = "scene.sequence_editor.view";
const STROKE_AUTOMASKING: &str = "scene.tool_settings.gpencil_sculpt";
const SHOWN_VIEWER: &str = "view.overlays.viewer";
const UNCONNECTED_ISSUE: &str = "#2300";

const MOTION_MODELS: [(&str, &str); 6] = [
    ("affine", "Affine"),
    ("loc", "Loc"),
    ("locrot", "LocRot"),
    ("locrotscale", "LocRotScale"),
    ("locscale", "LocScale"),
    ("perspective", "Perspective"),
];

const QUICK_SETUP_ROWS: [&str; 3] = ["property.language", "property.select_mouse", "property.spacebar_action"];

const PATTERN_MATCHES: [(&str, &str); 2] = [("keyframe", "KEYFRAME"), ("prev_frame", "PREV_FRAME")];

const TIMELINE_PREFERENCES: [(&str, &str); 9] = [
    ("cache_cloth", timeline::CACHE_CLOTH_KEY),
    ("cache_dynamicpaint", timeline::CACHE_DYNAMIC_PAINT_KEY),
    ("cache_particles", timeline::CACHE_PARTICLES_KEY),
    ("cache_rigidbody", timeline::CACHE_RIGID_BODY_KEY),
    ("cache_simulation_nodes", timeline::CACHE_SIMULATION_NODES_KEY),
    ("cache_smoke", timeline::CACHE_SMOKE_KEY),
    ("cache_softbody", timeline::CACHE_SOFT_BODY_KEY),
    ("show_cache", timeline::SHOWS_CACHE_KEY),
    ("show_markers", timeline::SHOWS_MARKERS_KEY),
];

const TIMELINE_VIEW_PREFERENCES: [(&str, &str); 3] = [
    ("show_locked_time", timeline::LOCKS_TIME_KEY),
    ("show_only_errors", timeline::ONLY_ERRORS_KEY),
    ("show_seconds", timeline::SHOWS_SECONDS_KEY),
];

pub struct MenuSettingSite<'read> {
    pub area: &'read ScreenArea,
    pub area_key: String,
    pub engine: &'read dyn SnapshotReads,
    pub preferences: &'read AppWindowSnapshot,
    pub spreadsheet_shows_internal: bool,
    pub shows_status_bar: bool,
}

struct PreferenceChoices {
    path: String,
    chosen: ShownValue,
    choices: Vec<(String, String)>,
}

struct ConnectedRow {
    operation: PressedOperation,
    checked: Option<bool>,
    enabled: bool,
}

fn chosen_of(choices: &[(&str, &'static str)], word: &str) -> Option<&'static str> {
    choices.iter().find(|(named, _)| *named == word).map(|(_, choice)| *choice)
}

fn document_path(field: &str) -> Option<String> {
    let path = match field {
        "lock_markers" | "show_keys_from_selected_only" => format!("scene.{field}"),
        "lock_object_mode" | "use_transform_pivot_point_align" | "use_uv_select_island" => {
            format!("scene.tool_settings.{field}")
        }
        "use_lock_interface" => "scene.render.use_lock_interface".to_owned(),
        "use_automasking_layer_active"
        | "use_automasking_layer_stroke"
        | "use_automasking_material_active"
        | "use_automasking_material_stroke"
        | "use_automasking_stroke"
        | "use_scale_thickness" => format!("{STROKE_AUTOMASKING}.{field}"),
        _ if field.starts_with("use_automasking_") => format!("{AUTOMASKING_PATH}.{field}"),
        "use_zoom_to_fit" | "proxy_render_size" => format!("{SEQUENCER_VIEW}.{field}"),
        _ => return None,
    };

    Some(path)
}

fn text_flag(field: &str) -> Option<ViewFlag> {
    match field {
        "show_line_highlight" => Some(ViewFlag::LineHighlight),
        "show_line_numbers" => Some(ViewFlag::LineNumbers),
        "show_syntax_highlight" => Some(ViewFlag::SyntaxHighlight),
        "show_word_wrap" => Some(ViewFlag::WordWrap),
        "use_live_edit" => Some(ViewFlag::LiveEdit),
        _ => None,
    }
}

fn image_item(field: &str) -> Option<ImageMenuItem> {
    match field {
        "lock_bounds" => Some(ImageMenuItem::PropertyLockBounds),
        "show_metadata" => Some(ImageMenuItem::PropertyShowMetadata),
        "show_region_tool_header" => Some(ImageMenuItem::PropertyShowRegionToolHeader),
        "show_region_toolbar" => Some(ImageMenuItem::PropertyShowRegionToolbar),
        "show_region_ui" => Some(ImageMenuItem::PropertyShowRegionUi),
        "show_uv_local_view" => Some(ImageMenuItem::PropertyShowUvLocalView),
        "use_live_unwrap" => Some(ImageMenuItem::PropertyUseLiveUnwrap),
        "use_realtime_update" => Some(ImageMenuItem::PropertyUseRealtimeUpdate),
        "use_uv_custom_region" => Some(ImageMenuItem::PropertyUseUvCustomRegion),
        _ => None,
    }
}

impl MenuSettingSite<'_> {
    fn setting(&self, field: &str, target: MenuSettingTarget, checked: bool) -> ConnectedRow {
        let setting = MenuSetting { key: format!("{PROPERTY_PREFIX}{field}"), area: self.area.id, target };

        ConnectedRow { operation: PressedOperation::MenuSetting(setting), checked: Some(checked), enabled: true }
    }

    fn region_row(&self, region: RegionType) -> ConnectedRow {
        let toggled = PressedOperation::ToggleAreaRegion { region };
        let (shown, enabled) = match region {
            RegionType::Hud => (self.area.shows_operation_panel(), self.area.region().family().hosts_operation_panel()),
            _ => (self.area.is_region_shown(region), self.area.has_region(region)),
        };

        ConnectedRow {
            operation: PressedOperation::InArea { area: self.area.id, operation: Box::new(toggled) },
            checked: Some(shown),
            enabled,
        }
    }

    fn document_row(&self, field: &str, path: String) -> Option<ConnectedRow> {
        let ShownValue::Flag(on) = live_property_of(self.engine, &path).value else { return None };

        Some(self.setting(field, MenuSettingTarget::Document { path, shown: ShownValue::Flag(!on) }, on))
    }

    fn choice_row(&self, field: &str, path: String, choice: &str) -> ConnectedRow {
        let shown = ShownValue::Choice(choice.to_owned());
        let on = live_property_of(self.engine, &path).value == shown;

        self.setting(field, MenuSettingTarget::Document { path, shown }, on)
    }

    fn shown_clip_path(&self, holder: &str) -> Option<String> {
        self.engine.editors_movie_clip().map(|clip| clip_path(clip, holder))
    }

    fn timeline_row(&self, field: &str) -> Option<ConnectedRow> {
        let (_, path) = TIMELINE_VIEW_PREFERENCES.into_iter().find(|(named, _)| *named == field)?;
        let on = preference_value(path, &self.preferences.values) == ShownValue::Flag(true);

        Some(self.setting(
            field,
            MenuSettingTarget::Preference { path: path.to_owned(), shown: ShownValue::Flag(!on) },
            on,
        ))
    }

    fn media_flag_row(&self, field: &str, flag: MediaAreaFlag) -> ConnectedRow {
        let on = MediaAreaSettings::of(self.engine, &self.area_key).shows(flag);

        self.setting(field, MenuSettingTarget::MediaArea { flag, shown: !on }, on)
    }

    fn media_row(&self, field: &str, editor: MediaEditorKind) -> Option<ConnectedRow> {
        match (field, editor) {
            ("show_seconds", MediaEditorKind::Clip) => Some(self.media_flag_row(field, MediaAreaFlag::ClipTimecode)),
            ("show_seconds", _) => Some(self.media_flag_row(field, MediaAreaFlag::SequencerTimecode)),
            ("show_locked_time", MediaEditorKind::Sequencer) => {
                Some(self.media_flag_row(field, MediaAreaFlag::LockedTime))
            }
            ("show_transform_preview", MediaEditorKind::Sequencer) => {
                Some(self.media_flag_row(field, MediaAreaFlag::TransformPreview))
            }
            ("show_metadata", MediaEditorKind::Clip) => Some(self.media_flag_row(field, MediaAreaFlag::ClipMetadata)),
            ("use_clamp_view", MediaEditorKind::Sequencer) => {
                Some(self.media_flag_row(field, MediaAreaFlag::ClampedView))
            }
            ("show_markers", _) | ("use_marker_sync", MediaEditorKind::Sequencer) => {
                self.document_row(field, format!("{SEQUENCER_VIEW}.{field}"))
            }
            _ => self.clip_row(field),
        }
    }

    fn preference_row(&self, field: &str, path: &'static str) -> ConnectedRow {
        let on = preference_value(path, &self.preferences.values) != ShownValue::Flag(false);

        self.setting(field, MenuSettingTarget::Preference { path: path.to_owned(), shown: ShownValue::Flag(!on) }, on)
    }

    fn clip_row(&self, field: &str) -> Option<ConnectedRow> {
        if let Some(choice) = field.strip_prefix(MOTION_MODEL_PREFIX) {
            let path = self.shown_clip_path(&format!("{ACTIVE_TRACK}.motion_model"))?;

            return chosen_of(&MOTION_MODELS, choice).map(|choice| self.choice_row(field, path, choice));
        }
        if let Some(choice) = field.strip_prefix(PATTERN_MATCH_PREFIX) {
            let path = self.shown_clip_path(&format!("{ACTIVE_TRACK}.pattern_match"))?;

            return chosen_of(&PATTERN_MATCHES, choice).map(|choice| self.choice_row(field, path, choice));
        }

        let holder = match field {
            "use_brute" | "use_normalization" => format!("{ACTIVE_TRACK}.{field}"),
            "use_tripod_solver" => format!("tracking.settings.{field}"),
            _ => return None,
        };

        self.document_row(field, self.shown_clip_path(&holder)?)
    }

    fn animation_row(&self, field: &str, editor: AnimationEditorKind) -> Option<ConnectedRow> {
        let state = self.engine.animation_area();

        if field == "show_cursor" && editor == AnimationEditorKind::Graph {
            let on = state.defaults.flag(&shows_cursor_key(&self.area_key), true);

            return Some(self.setting(field, MenuSettingTarget::GraphCursor { shown: !on }, on));
        }

        let toggle = AnimationViewToggle::ALL
            .into_iter()
            .find(|toggle| toggle.property_id().strip_prefix(PROPERTY_PREFIX) == Some(field))?;

        Some(self.setting(field, MenuSettingTarget::AnimationView(toggle), state.is_on(toggle, &self.area_key)))
    }

    fn text_row(&self, field: &str) -> Option<ConnectedRow> {
        if field == "use_module" {
            let registers = self.engine.text(self.engine.shown_text()?)?.use_module;

            return Some(self.setting(field, MenuSettingTarget::TextRegisters { registers: !registers }, registers));
        }

        let flag = text_flag(field)?;
        let region = self.area.typed_region::<TextEditorRegion>()?;

        Some(self.setting(field, MenuSettingTarget::TextView(flag), region.shows_view(flag)))
    }

    fn image_row(&self, field: &str) -> Option<ConnectedRow> {
        let item = image_item(field)?;
        let state = self.area.typed_region::<ImageEditorRegion>()?.menu_item_state(item);
        let row = self.setting(field, MenuSettingTarget::Image(item), state.on == Some(true));

        Some(ConnectedRow { enabled: state.enabled, ..row })
    }

    fn viewer_row(&self) -> Option<ConnectedRow> {
        let shown = self.area.typed_region::<ViewportChromeRegion>()?.snapshot();
        let ShownValue::Flag(on) = *shown.panels.values.get(SHOWN_VIEWER)? else { return None };
        let change = SettingChange::new(SHOWN_VIEWER, ShownValue::Flag(!on));
        let operation = PressedOperation::Chrome(ChromeCommand::ChangeSetting { change });

        Some(ConnectedRow { operation, checked: Some(on), enabled: true })
    }

    fn viewport_row(&self, field: &str) -> Option<ConnectedRow> {
        let command = match field {
            "show_viewer" => return self.viewer_row(),
            "show_gizmo" => ChromeCommand::ToggleGizmos,
            "show_overlays" => ChromeCommand::ToggleOverlays,
            _ => return None,
        };
        let shown = self.area.typed_region::<ViewportChromeRegion>()?.snapshot();
        let on = if field == "show_gizmo" { shown.gizmos_shown } else { shown.overlays_shown };

        Some(ConnectedRow { operation: PressedOperation::Chrome(command), checked: Some(on), enabled: true })
    }

    fn editor_row(&self, field: &str) -> Option<ConnectedRow> {
        match self.area.region().family() {
            AreaFamily::Viewport => self.viewport_row(field),
            AreaFamily::Image | AreaFamily::Uv => self.image_row(field),
            AreaFamily::Animation(editor) => self.animation_row(field, editor),
            AreaFamily::Text => self.text_row(field),
            AreaFamily::Spreadsheet if field == "show_internal_attributes" => {
                self.area.typed_region::<SpreadsheetRegion>()?;

                let on = self.spreadsheet_shows_internal;

                Some(self.setting(field, MenuSettingTarget::InternalAttributes { shown: !on }, on))
            }
            AreaFamily::Timeline => self.timeline_row(field),
            AreaFamily::Media(editor) => self.media_row(field, editor),
            _ => None,
        }
    }

    fn connected(&self, key: &str) -> Option<ConnectedRow> {
        let field = key.strip_prefix(PROPERTY_PREFIX)?;

        if let Some(row) = self.editor_row(field) {
            return Some(row);
        }
        if let Some(region) =
            RegionType::ALL.into_iter().find(|region| region.show_flag().is_some_and(|flag| flag.name() == field))
        {
            return Some(self.region_row(region));
        }

        match field {
            "show_statusbar" => Some(self.setting(field, MenuSettingTarget::StatusBar, self.shows_status_bar)),
            "use_preferences_save" => Some(self.preference_row(field, AUTO_SAVE_PATH)),
            _ => {
                let drawn = matches!(self.area.region().family(), AreaFamily::Timeline | AreaFamily::Animation(_));
                let stored = TIMELINE_PREFERENCES.iter().find(|(named, _)| drawn && *named == field);

                match stored {
                    Some((_, path)) => Some(self.preference_row(field, path)),
                    None => self.document_row(field, document_path(field)?),
                }
            }
        }
    }

    fn keymap_choices(&self, field: &str) -> Option<PreferenceChoices> {
        let preference = KeymapPreferences::all().iter().find(|preference| preference.id == field)?;
        let chosen = HeldKeymap::read(|keymap| KeymapPreferences::value_of(preference, keymap.choices()));

        Some(PreferenceChoices {
            path: format!("{KEYMAP_PREFERENCE_PREFIX}{field}"),
            chosen: ShownValue::Choice(chosen),
            choices: preference.choices.iter().map(|choice| (choice.id.clone(), choice.title.clone())).collect(),
        })
    }

    fn language_choices(&self) -> Option<PreferenceChoices> {
        let listed = self.preferences.lists.get(&choices_list_name(LANGUAGE_PATH))?;

        Some(PreferenceChoices {
            path: LANGUAGE_PATH.to_owned(),
            chosen: preference_value(LANGUAGE_PATH, &self.preferences.values),
            choices: listed.iter().map(|entry| (entry.id.clone(), entry.label.clone())).collect(),
        })
    }

    fn preference_choice_rows(&self, key: &str) -> Vec<MenuRow> {
        if !is_quick_setup_row(key) {
            return Vec::new();
        }

        let field = key.strip_prefix(PROPERTY_PREFIX).unwrap_or_default();
        let found = if field == "language" { self.language_choices() } else { self.keymap_choices(field) };
        let Some(PreferenceChoices { path, chosen, choices }) = found else { return Vec::new() };

        choices
            .into_iter()
            .map(|(identifier, label)| {
                let on = match &chosen {
                    ShownValue::Choice(word) | ShownValue::Text(word) => *word == identifier,
                    _ => false,
                };
                let target =
                    MenuSettingTarget::Preference { path: path.clone(), shown: ShownValue::Choice(identifier.clone()) };
                let connected = self.setting(field, target, on);

                MenuRow {
                    key: format!("{key}.{identifier}"),
                    label,
                    enabled: true,
                    checked: connected.checked,
                    one_of_many: true,
                    operation: Some(ChoiceMenuOperation::Session(connected.operation)),
                    ..MenuRow::default()
                }
            })
            .collect()
    }

    fn choice_rows(&self, key: &str) -> Vec<MenuRow> {
        let preference_rows = self.preference_choice_rows(key);

        if !preference_rows.is_empty() {
            return preference_rows;
        }

        let field = key.strip_prefix(PROPERTY_PREFIX).unwrap_or_default();
        let Some(path) = document_path(field) else { return Vec::new() };
        let Some(PropertyControl::Choice { options, .. }) = live_property_of(self.engine, &path).control else {
            return Vec::new();
        };

        options.iter().map(|option| self.option_row(field, &path, option)).collect()
    }

    fn option_row(&self, field: &str, path: &str, option: &ChoiceOption) -> MenuRow {
        let connected = self.choice_row(field, path.to_owned(), &option.identifier);

        MenuRow {
            key: format!("{PROPERTY_PREFIX}{field}.{}", option.identifier),
            label: option.label.clone(),
            icon: option.icon.clone(),
            enabled: option.arrives.is_none(),
            arrives: option.arrives.clone(),
            checked: connected.checked,
            one_of_many: true,
            operation: Some(ChoiceMenuOperation::Session(connected.operation)),
            ..MenuRow::default()
        }
    }

    fn connect_row(&self, row: &mut MenuRow) {
        if !row.submenu.is_empty() {
            self.connect_rows(&mut row.submenu);

            return;
        }
        if !row.key.starts_with(PROPERTY_PREFIX) {
            return;
        }

        if let Some(connected) = self.connected(&row.key) {
            row.operation = Some(ChoiceMenuOperation::Session(connected.operation));
            row.checked = connected.checked;
            row.enabled = connected.enabled;
            row.arrives = None;

            return;
        }

        let choices = self.choice_rows(&row.key);

        if !choices.is_empty() {
            row.submenu = choices;
            row.enabled = true;
            row.arrives = None;
        } else if row.operation.is_none() {
            row.enabled = false;
            row.arrives.get_or_insert_with(|| UNCONNECTED_ISSUE.to_owned());
        }
    }

    fn connect_rows(&self, rows: &mut [MenuRow]) {
        for row in rows {
            self.connect_row(row);
        }
    }

    pub fn connect_menu(&self, spec: &mut PopupSpec) {
        if let PopupContent::MenuList(list) = &mut spec.content {
            if list.searched_menu.as_deref() == Some(COLOUR_SPACE_MENU) {
                let spaces = colour_space_rows(self.area, self.engine);

                if !spaces.is_empty() {
                    list.rows = spaces;

                    return;
                }
            }

            self.connect_rows(&mut list.rows);
        }
    }
}

pub fn is_quick_setup_row(key: &str) -> bool {
    QUICK_SETUP_ROWS.contains(&key)
}

pub fn holds_setting_rows(spec: &PopupSpec) -> bool {
    fn holds(rows: &[MenuRow]) -> bool {
        rows.iter().any(|row| row.key.starts_with(PROPERTY_PREFIX) || holds(&row.submenu))
    }

    matches!(&spec.content, PopupContent::MenuList(list) if holds(&list.rows))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::popup::menu_list_spec::MenuListSpec;
    use crate::popup::popup_geometry::PopupPlacement;
    use crate::popup::popup_geometry::SpecRect;

    #[test]
    fn every_automasking_row_names_the_settings_that_hold_it() {
        assert_eq!(
            document_path("use_automasking_topology"),
            Some("scene.tool_settings.sculpt.mesh_automasking_settings.use_automasking_topology".to_owned())
        );
        assert_eq!(
            document_path("use_automasking_layer_active"),
            Some("scene.tool_settings.gpencil_sculpt.use_automasking_layer_active".to_owned())
        );
        assert_eq!(document_path("show_transform_preview"), None);
        assert_eq!(
            document_path("use_scale_thickness").as_deref(),
            Some("scene.tool_settings.gpencil_sculpt.use_scale_thickness")
        );
    }

    #[test]
    fn the_track_choices_name_the_engine_s_own_words() {
        assert_eq!(chosen_of(&MOTION_MODELS, "affine"), Some("Affine"));
        assert_eq!(chosen_of(&PATTERN_MATCHES, "prev_frame"), Some("PREV_FRAME"));
        assert_eq!(chosen_of(&PATTERN_MATCHES, "affine"), None);
    }

    #[test]
    fn a_menu_holds_setting_rows_also_inside_a_submenu() {
        let menu_of = |rows: Vec<MenuRow>| PopupSpec {
            anchor: SpecRect::default(),
            confine: SpecRect::default(),
            placement: PopupPlacement::BelowAnchor,
            opened_seconds: 0.0,
            closes_on_leave: false,
            anchor_shows_text: false,
            content: PopupContent::MenuList(MenuListSpec { rows, ..MenuListSpec::default() }),
        };
        let setting = MenuRow { key: "property.show_cache".to_owned(), ..MenuRow::default() };
        let nested = MenuRow { submenu: vec![setting], ..MenuRow::default() };

        assert!(holds_setting_rows(&menu_of(vec![nested])));
        assert!(!holds_setting_rows(&menu_of(vec![MenuRow::default()])));
    }
}
