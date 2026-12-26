use std::collections::HashMap;
use std::time::{Duration, Instant};

use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::rigging::studio_light_library::StudioLightKind;
use melyth_engine_session::studio_light_entry::StudioLightEntry;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::fields::panel_field::PanelField;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_frame::{PlacedRegion, RegionAlignment, RegionType};
use melyth_interface::panels::panel_row::PanelRow;
use melyth_interface::panels::recorded_tables::recorded_panels_of_tab;
use melyth_interface::panels::studio_light_rows::{InstalledLight, light_operation};
use melyth_interface::preferences_editor::preferences_header::{AUTO_SAVE_PATH, preferences_header_rows};
use melyth_interface::preferences_editor::preferences_section::{
    ACTIVE_SECTION_PATH, NAVIGATION_TAB, PreferencesSection,
};
use melyth_interface::preferences_editor::preferences_values::preferences_content;
use melyth_interface::region::tab_layout::{panels_of_tab, property_paths_of};
use melyth_interface::screen::part_region_factory::region_frames_of;
use melyth_interface::screen::preferences_area::PreferencesArea;
use melyth_interface::screen::region_frame_tables::{
    PREFERENCES_NARROW_NAVIGATION_POINTS, PREFERENCES_NAVIGATION_POINTS,
};
use melyth_interface::screen::screen_area_tree::ScreenEditor;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const AREA_WIDTH_POINTS: f32 = 900.0;
const AREA_HEIGHT_POINTS: f32 = 600.0;
const NARROW_AREA_WIDTH_POINTS: f32 = 400.0;
const PIXELS_PER_POINT: f32 = 2.0;
const PLACED_PIXELS_PER_POINT: f32 = 1.0;
const UI_SCALE_PATH: &str = "Preferences.view.ui_scale";
const CHANGED_UI_SCALE: f64 = 1.5;
const SEARCH_FILTER_PATH: &str = "SpacePreferences.search_filter";
const DEVELOPER_EXTRAS_PATH: &str = "Preferences.view.show_developer_ui";
const VIEWPORT_DEBUG_PATH: &str = "Preferences.experimental.use_viewport_debug";
const CHOSEN_SECTION: PreferencesSection = PreferencesSection::Keymap;
const INTERACTION_BUDGET: Duration = Duration::from_millis(1);
const DRAW_BUDGET: Duration = Duration::from_millis(2);

fn area_rect() -> PointRect {
    PointRect::new(0.0, 0.0, AREA_WIDTH_POINTS, AREA_HEIGHT_POINTS)
}

fn loaded_atlas() -> GlyphAtlas {
    GlyphAtlas::new(INTERFACE_FONT_BYTES, PIXELS_PER_POINT)
        .unwrap_or_else(|error| panic!("the interface font reads: {error}"))
}

fn laid_area(atlas: &mut GlyphAtlas) -> PreferencesArea {
    let mut area = PreferencesArea::new();

    area.laid_out(area_rect(), atlas);

    area
}

fn placed_of(placed: &[PlacedRegion], region: RegionType) -> PlacedRegion {
    placed.iter().copied().find(|shown| shown.region == region).unwrap_or_else(|| panic!("{region:?} is not placed"))
}

fn centre_of(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + rect.width * 0.5, y: rect.y + rect.height * 0.5 }
}

fn section_option(targets: &[HitTarget], section: PreferencesSection) -> Option<HitTarget> {
    targets
        .iter()
        .find(|target| match &target.action {
            HitAction::SetProperty {
                field,
                control: PropertyControl::Choice { options, .. },
                element: Some(element),
                ..
            } => {
                field.path() == ACTIVE_SECTION_PATH
                    && options
                        .get(usize::from(*element))
                        .is_some_and(|option| option.identifier == section.identifier())
            }
            _ => false,
        })
        .cloned()
}

fn clicked(area: &mut PreferencesArea, point: RegionPoint) -> Vec<RegionCommand> {
    let modifiers = KeyModifiers::default();
    let button = LogicalPointerButton::Primary;
    let mut commands = Vec::new();

    commands.extend(area.respond(&RegionEvent::PointerMoved { point, modifiers }).commands);
    commands.extend(area.respond(&RegionEvent::PointerPressed { point, button, modifiers, clicks: 1 }).commands);
    commands.extend(area.respond(&RegionEvent::PointerReleased { point, button, modifiers }).commands);

    commands
}

#[test]
fn the_preferences_regions_follow_the_reference_order_and_alignment() {
    let frames = region_frames_of(&ScreenEditor::Preferences, "", None);
    let shape: Vec<(RegionType, RegionAlignment)> =
        frames.frames().iter().map(|frame| (frame.region, frame.alignment)).collect();
    let execute = frames.frame(RegionType::Execute).unwrap_or_else(|| panic!("the execute region is listed"));

    assert_eq!(
        shape,
        vec![
            (RegionType::Header, RegionAlignment::Bottom),
            (RegionType::Ui, RegionAlignment::Left),
            (RegionType::Execute, RegionAlignment::Bottom),
            (RegionType::Window, RegionAlignment::None),
        ],
        "space_userpref.cc:44-88 lists the header, the navigation, the execute region and the window, in that order"
    );
    assert!(execute.splits_previous && !execute.resizable && execute.hidden);
    assert_eq!(frames.frame(RegionType::Ui).map(|frame| frame.preferred_points), Some(PREFERENCES_NAVIGATION_POINTS));
}

#[test]
fn a_narrow_area_opens_the_narrow_navigation() {
    let narrow = region_frames_of(&ScreenEditor::Preferences, "", Some(NARROW_AREA_WIDTH_POINTS));
    let wide = region_frames_of(&ScreenEditor::Preferences, "", Some(AREA_WIDTH_POINTS));

    assert_eq!(narrow.frame(RegionType::Ui).map(|frame| frame.size_points), Some(PREFERENCES_NARROW_NAVIGATION_POINTS));
    assert_eq!(wide.frame(RegionType::Ui).map(|frame| frame.size_points), Some(0));
}

#[test]
fn the_execute_region_splits_the_bottom_of_the_navigation_column() {
    let mut frames = region_frames_of(&ScreenEditor::Preferences, "", None);

    frames.set_shown(RegionType::Header, false);
    frames.set_shown(RegionType::Execute, true);

    let placed = frames.placed(area_rect(), PLACED_PIXELS_PER_POINT);
    let navigation = placed_of(&placed, RegionType::Ui).rect.unwrap_or_else(|| panic!("the navigation is shown"));
    let execute = placed_of(&placed, RegionType::Execute).rect.unwrap_or_else(|| panic!("the execute region is shown"));
    let window = placed_of(&placed, RegionType::Window).rect.unwrap_or_else(|| panic!("the window is shown"));

    assert_eq!((execute.x, execute.width), (navigation.x, navigation.width));
    assert_eq!(execute.y, navigation.y + navigation.height);
    assert_eq!(execute.max_y(), AREA_HEIGHT_POINTS);
    assert_eq!(window.x, navigation.max_x());
    assert_eq!(window.max_x(), AREA_WIDTH_POINTS);
}

#[test]
fn every_section_lays_out_the_panels_recorded_for_its_tab() {
    let mut atlas = loaded_atlas();

    for section in PreferencesSection::ALL {
        let mut area = PreferencesArea::new();

        area.adopt_preference_value(ACTIVE_SECTION_PATH, &ShownValue::Choice(section.identifier().to_owned()));
        area.laid_out(area_rect(), &mut atlas);

        let panels = recorded_panels_of_tab(section.tab());
        if panels.is_empty() {
            continue;
        }

        let recorded: Vec<&str> = panels.iter().map(|panel| panel.title.as_str()).collect();
        let always_shown = panels.iter().any(|panel| panel.shown_when.is_none() && panel.parent.is_none());
        let shown = area.page_panel_titles();

        assert_eq!(area.section(), section);
        assert!(
            shown.iter().all(|title| recorded.contains(title)),
            "{section:?} shows {shown:?}, recorded {recorded:?}"
        );
        assert!(!always_shown || !shown.is_empty(), "{section:?} shows none of {recorded:?}");
    }
}

#[test]
fn the_themes_section_binds_the_worn_theme() {
    let mut atlas = loaded_atlas();
    let mut area = PreferencesArea::new();
    let themes = property_paths_of(&panels_of_tab(PreferencesSection::Themes.tab(), &preferences_content()));

    area.adopt_preference_value(
        ACTIVE_SECTION_PATH,
        &ShownValue::Choice(PreferencesSection::Themes.identifier().to_owned()),
    );
    area.laid_out(area_rect(), &mut atlas);

    assert!(!area.page_panel_titles().is_empty(), "the Themes section shows its panels");

    for path in [
        "Theme.active_preset",
        "Theme.user_interface.wcol_regular.inner",
        "Theme.outliner.space.back",
        "Theme.node_editor.geometry_node",
        "Theme.common.anim.playhead",
        "Theme.strip_color.8.color",
    ] {
        assert!(themes.iter().any(|bound| bound == path), "the Themes section binds {path}");
    }
}

#[test]
fn the_lights_section_lists_installed_lights_and_binds_the_light_editor() {
    let mut atlas = loaded_atlas();
    let mut area = PreferencesArea::new();
    let lights = property_paths_of(&panels_of_tab(PreferencesSection::Lights.tab(), &preferences_content()));
    let entry =
        StudioLightEntry { name: "key.sl".to_owned(), kind: StudioLightKind::Studio, installed: true, light: None };

    assert!(area.adopt_installed_lights(vec![InstalledLight { entry, picture: 7 }]));
    assert!(area.shown_installed_lights().is_empty(), "only the Lights section draws them");

    area.adopt_preference_value(
        ACTIVE_SECTION_PATH,
        &ShownValue::Choice(PreferencesSection::Lights.identifier().to_owned()),
    );

    let removal = light_operation(OperatorId::PREFERENCES_STUDIOLIGHT_UNINSTALL, StudioLightKind::Studio, "key.sl");
    let laid = area.laid_out(area_rect(), &mut atlas);

    assert!(
        laid.hits.targets.iter().any(|target| target.action == HitAction::RunOperator { operation: removal.clone() })
    );
    assert_eq!(area.page_panel_titles(), ["Studio Lights", "MatCaps", "HDRIs"]);

    for path in [
        "Preferences.system.solid_lights[3].direction",
        "Preferences.system.light_ambient",
        "Preferences.system.use_studio_light_edit",
    ] {
        assert!(lights.iter().any(|bound| bound == path), "the Lights section binds {path}: {lights:?}");
    }
}

#[test]
fn rows_rooted_at_the_preferences_owner_are_kept() {
    let content = preferences_content();
    let navigation = property_paths_of(&panels_of_tab(NAVIGATION_TAB, &content));
    let interface = property_paths_of(&panels_of_tab(PreferencesSection::Interface.tab(), &content));

    assert!(
        navigation.iter().any(|path| path == ACTIVE_SECTION_PATH),
        "the navigation binds {ACTIVE_SECTION_PATH}: {navigation:?}"
    );
    assert!(interface.iter().any(|path| path == UI_SCALE_PATH), "the Interface section binds {UI_SCALE_PATH}");
}

#[test]
fn choosing_a_section_is_the_typed_press_of_its_option() {
    let mut atlas = loaded_atlas();
    let mut area = laid_area(&mut atlas);
    let targets: Vec<HitTarget> = area.laid_out(area_rect(), &mut atlas).hits.targets.iter().cloned().collect();
    let option = section_option(&targets, CHOSEN_SECTION).unwrap_or_else(|| panic!("the navigation lists Keymap"));
    let chosen_key = PanelField::of(ACTIVE_SECTION_PATH).key();
    let commands = clicked(&mut area, centre_of(option.rect));
    let set = commands.iter().find_map(|command| match command {
        RegionCommand::SetProperty { field, value: chosen, .. } if field.key() == chosen_key => {
            Some((field.clone(), chosen.clone()))
        }
        _ => None,
    });
    let (field, chosen) = set.unwrap_or_else(|| panic!("the press sets the active section: {commands:?}"));

    assert_eq!(chosen, ShownValue::Choice(CHOSEN_SECTION.identifier().to_owned()));

    area.adopt_preference_value(field.path(), &chosen);
    area.laid_out(area_rect(), &mut atlas);

    assert_eq!(area.section(), CHOSEN_SECTION);
    assert!(!area.page_panel_titles().is_empty(), "the Keymap section shows its recorded panel");
    assert!(area.holds_current_keymap(), "the Keymap section shows the keymap in use");
}

#[test]
fn a_preference_change_reaches_only_the_widgets_reading_it() {
    let mut atlas = loaded_atlas();
    let mut area = laid_area(&mut atlas);
    let changed = FieldKey::whole(PanelField::of(UI_SCALE_PATH).key());
    let readers = area.sectioned_tree().widgets_reading(changed);
    let sections_built = area.sectioned_tree().section_builds();

    assert!(!readers.is_empty(), "the Interface section draws Resolution Scale");

    area.adopt_preference_value(UI_SCALE_PATH, &ShownValue::Real(CHANGED_UI_SCALE));
    area.laid_out(area_rect(), &mut atlas);

    let radius = area.last_blast_radius();

    assert!(radius.widgets_repainted >= 1, "the reading widget repaints");
    assert!(radius.widgets_repainted as usize <= readers.len(), "{radius:?} reached widgets that do not read the key");
    assert_eq!(area.sectioned_tree().section_builds(), sections_built, "a value change rebuilt a section");
}

#[test]
fn a_key_reaches_its_readers_in_every_preferences_area() {
    let mut atlas = loaded_atlas();
    let first = laid_area(&mut atlas);
    let second = laid_area(&mut atlas);
    let changed = FieldKey::whole(PanelField::of(UI_SCALE_PATH).key());
    let first_readers = first.sectioned_tree().widgets_reading(changed);
    let second_readers = second.sectioned_tree().widgets_reading(changed);

    assert!(!first_readers.is_empty());
    assert_eq!(first_readers.len(), second_readers.len());
}

#[test]
fn hiding_the_header_drops_its_region() {
    let mut atlas = loaded_atlas();
    let mut area = laid_area(&mut atlas);

    assert!(area.region_rects().header.is_some());

    area.hide_header();
    area.laid_out(area_rect(), &mut atlas);

    assert!(!area.shows_header());
    assert!(area.region_rects().header.is_none());
}

#[test]
fn an_interaction_and_a_redraw_meet_their_budgets() {
    let mut atlas = loaded_atlas();
    let mut area = laid_area(&mut atlas);
    let point = area.region_rects().window.map_or(RegionPoint { x: 0.0, y: 0.0 }, centre_of);
    let modifiers = KeyModifiers::default();

    area.respond(&RegionEvent::PointerMoved { point, modifiers });

    let interaction = Instant::now();

    area.respond(&RegionEvent::PointerMoved { point: RegionPoint { x: point.x + 1.0, y: point.y }, modifiers });

    let interaction_time = interaction.elapsed();

    area.adopt_preference_value(UI_SCALE_PATH, &ShownValue::Real(CHANGED_UI_SCALE));

    let draw = Instant::now();

    area.laid_out(area_rect(), &mut atlas);

    let draw_time = draw.elapsed();

    assert!(interaction_time < INTERACTION_BUDGET, "a pointer move took {interaction_time:?}");
    assert!(draw_time < DRAW_BUDGET, "a redraw after a value change took {draw_time:?}");
}

fn tooltipped_operators(rows: &[PanelRow], tooltip: &str, found: &mut Vec<(String, PanelRow)>) {
    for row in rows {
        match row {
            PanelRow::Operator { .. } => found.push((tooltip.to_owned(), row.clone())),
            PanelRow::Tooltip { text, children } => tooltipped_operators(children, text, found),
            other => tooltipped_operators(other.child_rows(), tooltip, found),
        }
    }
}

#[test]
fn save_preferences_without_auto_save_can_be_pressed() {
    let values = HashMap::from([(AUTO_SAVE_PATH.to_owned(), ShownValue::Flag(false))]);
    let mut found = Vec::new();

    tooltipped_operators(&preferences_header_rows(&values, true), "", &mut found);

    let expected = PanelRow::Operator {
        operation: PressedOperation::of_operator(OperatorId::WM_SAVE_USERPREF),
        label: "Save Preferences".to_owned(),
        icon: None,
        enabled: true,
    };

    assert!(found.iter().any(|(_, row)| *row == expected), "the header holds Save Preferences: {found:?}");
}

#[test]
fn developer_tools_offers_viewport_debug_only_with_developer_extras_on() {
    let mut atlas = loaded_atlas();
    let mut area = PreferencesArea::new();
    let section = PreferencesSection::DeveloperTools.identifier().to_owned();

    area.adopt_preference_value(ACTIVE_SECTION_PATH, &ShownValue::Choice(section));
    area.laid_out(area_rect(), &mut atlas);
    assert!(area.page_panel_titles().is_empty(), "the page is empty without Developer Extras");

    area.adopt_preference_value(DEVELOPER_EXTRAS_PATH, &ShownValue::Flag(true));

    let laid = area.laid_out(area_rect(), &mut atlas);

    assert!(laid.hits.targets.iter().any(|target| target.control_id == VIEWPORT_DEBUG_PATH && target.enabled));
}

#[test]
fn a_search_moves_to_the_section_that_holds_a_match_and_stays_when_nothing_matches() {
    let mut atlas = loaded_atlas();
    let mut area = PreferencesArea::new();

    area.laid_out(area_rect(), &mut atlas);

    let opened = area.section();

    area.adopt_preference_value(SEARCH_FILTER_PATH, &ShownValue::Text("no preference has this name".to_owned()));
    assert_eq!(area.section(), opened);

    area.adopt_preference_value(SEARCH_FILTER_PATH, &ShownValue::Text("Undo Steps".to_owned()));
    area.laid_out(area_rect(), &mut atlas);
    assert_ne!(area.section(), opened, "the section with the match is shown");
    assert!(!area.page_panel_titles().is_empty());
}
