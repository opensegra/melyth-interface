use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::popup::popup_identity::PopupIdentity;
use std::time::{Duration, Instant};

use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::app_windows::app_window::AppWindow;
use melyth_interface::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use melyth_interface::app_windows::form_region::FormRegion;
use melyth_interface::app_windows::preferences_pages::listed_choices::choices_list_name;
use melyth_interface::app_windows::preferences_pages::{
    animation_page, drivers_page, editing_page, file_paths_page, input_page, interface_page, keymap_page, lights_page,
    navigation_page, ndof_page, save_and_load_page, system_page, themes_page, viewport_page,
};
use melyth_interface::app_windows::preferences_region::REQUESTED_SECTION_TEXT;
use melyth_interface::app_windows::preferences_sections::{PREFERENCES_SECTIONS, preferences_page_form};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::panel_row::PanelLayout;

fn app_press(id: &str) -> PressedOperation {
    PressedOperation::parsed(id).unwrap_or_else(|| panic!("{id} names no operation"))
}

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const PAGE_VIEW: RegionView = RegionView { width_points: 560.0, height_points: 4000.0, scroll_y_points: 0.0 };
const TIMED_RUNS: usize = 50;
const LAYOUT_BUDGET: Duration = Duration::from_millis(1);

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    Ok(GlyphAtlas::new(&std::fs::read(SYSTEM_FONT_PATH)?, 2.0)?)
}

fn open_page(section: &str, snapshot: AppWindowSnapshot) -> Result<AppWindow, Box<dyn std::error::Error>> {
    let mut window = AppWindow::preferences_page(section)?;

    window.adopt(snapshot);

    Ok(window)
}

fn target(window: &mut AppWindow, control_id: &str, atlas: &mut GlyphAtlas) -> Option<HitTarget> {
    window.laid_out(&PAGE_VIEW, atlas).hits.targets.iter().find(|target| target.control_id == control_id).cloned()
}

fn has_target(window: &mut AppWindow, control_id: &str, atlas: &mut GlyphAtlas) -> bool {
    target(window, control_id, atlas).is_some()
}

fn click(window: &mut AppWindow, found: &HitTarget) -> Vec<RegionCommand> {
    let point = RegionPoint { x: found.rect.x + found.rect.width * 0.5, y: found.rect.y + found.rect.height * 0.5 };
    let modifiers = KeyModifiers::default();
    let mut commands = window
        .respond(&RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, clicks: 1 })
        .commands;

    commands.extend(
        window
            .respond(&RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers })
            .commands,
    );

    commands
}

fn flip_command(path: &str, now: bool) -> RegionCommand {
    RegionCommand::SetProperty { field: path.to_owned().into(), value: ShownValue::Flag(!now), gesture: None }
}

fn assert_toggle_flips(section: &str, path: &str) -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page(section, AppWindowSnapshot::default().with_value(path, ShownValue::Flag(false)))?;
    let found = target(&mut window, path, &mut atlas).ok_or(format!("{section} has no {path}"))?;

    assert_eq!(click(&mut window, &found), vec![flip_command(path, false)], "{section}: {path}");

    Ok(())
}

fn entry(id: &str, label: &str, detail: &str, enabled: bool) -> ListedEntry {
    ListedEntry { id: id.to_owned(), label: label.to_owned(), detail: detail.to_owned(), enabled, picture: 0 }
}

fn choices(path: &str, options: &[(&str, &str)]) -> (String, Vec<ListedEntry>) {
    (choices_list_name(path), options.iter().map(|(id, label)| entry(id, label, "", true)).collect())
}

const REFERENCE_PREFERENCES_PANELS: [&str; 25] = [
    "USERPREF_PT_addons_tags",
    "USERPREF_PT_experimental_new_features",
    "USERPREF_PT_experimental_prototypes",
    "USERPREF_PT_extensions_filter",
    "USERPREF_PT_file_paths_asset_libraries",
    "USERPREF_PT_studiolight_light_editor",
    "USERPREF_PT_studiolight_lights",
    "USERPREF_PT_studiolight_matcaps",
    "USERPREF_PT_studiolight_world",
    "USERPREF_PT_system_display_graphics",
    "USERPREF_PT_system_os_settings",
    "USERPREF_PT_theme",
    "USERPREF_PT_theme_bone_color_sets",
    "USERPREF_PT_theme_collection_colors",
    "USERPREF_PT_theme_color_sets",
    "USERPREF_PT_theme_interface_gizmos",
    "USERPREF_PT_theme_interface_icons",
    "USERPREF_PT_theme_interface_panel",
    "USERPREF_PT_theme_interface_state",
    "USERPREF_PT_theme_interface_styles",
    "USERPREF_PT_theme_interface_transparent_checker",
    "USERPREF_PT_theme_strip_colors",
    "USERPREF_PT_theme_text_style",
    "USERPREF_PT_theme_user_interface",
    "USERPREF_PT_vr_navigation",
];

fn drawn_panel_ids(panels: &[PanelLayout]) -> Vec<String> {
    let mut found = Vec::new();

    for panel in panels {
        found.push(panel.id.clone());
        found.extend(drawn_panel_ids(&panel.children));
    }

    found
}

#[test]
fn every_reference_preferences_panel_is_drawn_once_across_the_pages() {
    let snapshot = AppWindowSnapshot::default();
    let mut drawn: Vec<String> = Vec::new();

    for section in PREFERENCES_SECTIONS.iter().filter_map(|section| section.form) {
        drawn.extend(drawn_panel_ids(&(section.builder)(&snapshot).panels));
    }

    for class in REFERENCE_PREFERENCES_PANELS {
        let times = drawn.iter().filter(|id| *id == class).count();

        assert_eq!(times, 1, "{class} is drawn {times} times; the reference registers it once");
    }
}

#[test]
fn every_listed_section_and_the_ndof_page_has_a_page() {
    for section in PREFERENCES_SECTIONS.iter().filter(|section| section.arrives.is_none()) {
        assert!(preferences_page_form(section.id).is_some(), "{} has no page", section.id);
        assert!(AppWindow::preferences_page(section.id).is_ok());
    }

    assert!(preferences_page_form("ndof").is_some());
    assert!(preferences_page_form("no_such_section").is_none());
    assert!(!PREFERENCES_SECTIONS.iter().any(|section| section.id == "ndof"));
}

#[test]
fn the_host_can_ask_the_window_to_show_a_section() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = AppWindow::open("preferences")?;
    let asked = AppWindowSnapshot::default().with_text(REQUESTED_SECTION_TEXT, "lights");

    window.adopt(AppWindowSnapshot::default());
    assert!(
        window
            .laid_out(&PAGE_VIEW, &mut atlas)
            .hits
            .targets
            .iter()
            .all(|target| !target.control_id.starts_with("lights."))
    );
    window.adopt(asked);

    let shown = window
        .laid_out(&PAGE_VIEW, &mut atlas)
        .hits
        .targets
        .iter()
        .any(|target| target.control_id == "preferences.studiolight_install.studio");

    assert!(shown);

    Ok(())
}

#[test]
fn each_page_toggle_sends_its_path() -> TestOutcome {
    assert_toggle_flips("interface", interface_page::SPLASH_SCREEN_PATH)?;
    assert_toggle_flips("viewport", viewport_page::OBJECT_INFO_PATH)?;
    assert_toggle_flips("editing", &editing_page::duplicate_path("mesh"))?;
    assert_toggle_flips("animation", animation_page::KEY_LOCATION_PATH)?;
    assert_toggle_flips("input", input_page::CONTINUOUS_GRAB_PATH)?;
    assert_toggle_flips("navigation", navigation_page::AUTO_DEPTH_PATH)?;
    assert_toggle_flips("system", system_page::GLOBAL_UNDO_PATH)?;
    assert_toggle_flips("save_and_load", save_and_load_page::SAVE_PROMPT_PATH)?;
    assert_toggle_flips("ndof", ndof_page::SHOWS_ORBIT_AXIS_PATH)?;

    Ok(())
}

#[test]
fn lights_editor_opens_from_its_header_and_its_toggle_sends_its_path() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let snapshot = AppWindowSnapshot::default().with_value(lights_page::EDITING_PATH, ShownValue::Flag(false));
    let mut window = open_page("lights", snapshot)?;

    assert!(!has_target(&mut window, lights_page::EDITING_PATH, &mut atlas));

    let header = target(&mut window, lights_page::LIGHT_EDITOR_PANEL, &mut atlas).ok_or("no editor header")?;

    assert!(click(&mut window, &header).is_empty());

    let lamp = target(&mut window, &lights_page::lamp_path(0, "used"), &mut atlas).ok_or("no lamp")?;

    assert!(!lamp.enabled, "lamps wait for Edit Studio Light");

    let editing = target(&mut window, lights_page::EDITING_PATH, &mut atlas).ok_or("editor did not open")?;

    assert_eq!(click(&mut window, &editing), vec![flip_command(lights_page::EDITING_PATH, false)]);

    let lamp = target(&mut window, &lights_page::lamp_path(0, "used"), &mut atlas).ok_or("no lamp")?;

    assert!(lamp.enabled, "the edited value shows at once");

    Ok(())
}

#[test]
fn interface_operator_tooltips_follow_developer_extras() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("interface", AppWindowSnapshot::default())?;
    let locked = target(&mut window, interface_page::OPERATOR_TOOLTIPS_PATH, &mut atlas).ok_or("no row")?;

    assert!(!locked.enabled);
    window
        .adopt(AppWindowSnapshot::default().with_value(interface_page::DEVELOPER_EXTRAS_PATH, ShownValue::Flag(true)));

    let open = target(&mut window, interface_page::OPERATOR_TOOLTIPS_PATH, &mut atlas).ok_or("no row")?;

    assert!(open.enabled);

    Ok(())
}

#[test]
fn listed_choice_opens_the_options_the_host_lists_and_sets_the_chosen_one() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let (list, options) =
        choices(themes_page::THEME_PATH, &[("light", "Light"), ("dark", "Dark"), ("system", "System")]);
    let snapshot = AppWindowSnapshot::default()
        .with_value(themes_page::THEME_PATH, ShownValue::Text("light".to_owned()))
        .with_list(&list, options);
    let mut window = open_page("themes", snapshot)?;

    let found = window
        .laid_out(&PAGE_VIEW, &mut atlas)
        .hits
        .targets
        .iter()
        .filter(|target| target.control_id == themes_page::THEME_PATH)
        .count();

    assert_eq!(found, 3, "a segmented choice shows one button per option");

    let replied = window.respond(&RegionEvent::MenuChosen {
        control_id: themes_page::THEME_PATH.to_owned(),
        choice: MenuChoice::Value("dark".to_owned()),
    });

    assert_eq!(
        replied.commands,
        vec![RegionCommand::SetProperty {
            field: themes_page::THEME_PATH.into(),
            value: ShownValue::Choice("dark".to_owned()),
            gesture: None
        }]
    );

    Ok(())
}

#[test]
fn viewport_axes_size_rows_follow_the_axes_type() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("viewport", AppWindowSnapshot::default())?;

    assert!(!has_target(&mut window, viewport_page::SIMPLE_AXES_SIZE_PATH, &mut atlas));
    assert!(!has_target(&mut window, viewport_page::NAVIGATE_GIZMO_SIZE_PATH, &mut atlas));
    window
        .adopt(AppWindowSnapshot::default().with_value(viewport_page::SHOWS_SIMPLE_AXES_PATH, ShownValue::Flag(true)));
    assert!(has_target(&mut window, viewport_page::SIMPLE_AXES_BRIGHTNESS_PATH, &mut atlas));
    window.adopt(
        AppWindowSnapshot::default().with_value(viewport_page::SHOWS_NAVIGATION_GIZMO_PATH, ShownValue::Flag(true)),
    );
    assert!(has_target(&mut window, viewport_page::NAVIGATE_GIZMO_SIZE_PATH, &mut atlas));

    Ok(())
}

#[test]
fn lights_list_installed_entries_with_remove_and_copy() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let snapshot = AppWindowSnapshot::default()
        .with_list(lights_page::STUDIO_LIGHTS_LIST, vec![entry("rim.sl", "rim.sl", "", true)])
        .with_list(lights_page::MATCAPS_LIST, vec![entry("clay.png", "clay.png", "", true)]);
    let mut window = open_page("lights", snapshot)?;
    let copy = format!("{}rim.sl", lights_page::COPY_SETTINGS_OPERATOR_PREFIX);

    let copy_target = target(&mut window, &copy, &mut atlas).ok_or("no copy")?;

    assert!(has_target(&mut window, &format!("{}matcap.clay.png", lights_page::REMOVE_OPERATOR_PREFIX), &mut atlas));
    assert!(!has_target(&mut window, &format!("{}clay.png", lights_page::COPY_SETTINGS_OPERATOR_PREFIX), &mut atlas));
    assert_eq!(click(&mut window, &copy_target), vec![RegionCommand::RunOperator { operation: app_press(&copy) }]);

    Ok(())
}

#[test]
fn editing_lists_arriving_duplicates_disabled() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("editing", AppWindowSnapshot::default())?;
    let laid = window.laid_out(&PAGE_VIEW, &mut atlas);
    let arriving: Vec<&HitTarget> =
        laid.hits.targets.iter().filter(|target| target.control_id.starts_with("arriving.")).collect();

    assert!(arriving.len() >= 10);
    assert!(arriving.iter().all(|target| !target.enabled));

    Ok(())
}

#[test]
fn animation_zoom_rows_follow_the_zoom_type() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("animation", AppWindowSnapshot::default())?;

    assert!(!has_target(&mut window, animation_page::ZOOM_SECONDS_PATH, &mut atlas));
    window.adopt(
        AppWindowSnapshot::default().with_value(animation_page::SHOWS_ZOOM_SECONDS_PATH, ShownValue::Flag(true)),
    );
    assert!(has_target(&mut window, animation_page::ZOOM_SECONDS_PATH, &mut atlas));
    window.adopt(
        AppWindowSnapshot::default().with_value(animation_page::SHOWS_ZOOM_KEYFRAMES_PATH, ShownValue::Flag(true)),
    );
    assert!(has_target(&mut window, animation_page::ZOOM_KEYFRAMES_PATH, &mut atlas));

    Ok(())
}

#[test]
fn input_page_carries_the_ndof_sections_and_the_modifier_follows_emulation() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("input", AppWindowSnapshot::default())?;

    assert!(has_target(&mut window, ndof_page::LOCK_HORIZON_PATH, &mut atlas));

    let modifier = target(&mut window, input_page::EMULATION_MODIFIER_PATH, &mut atlas).ok_or("no modifier")?;

    assert!(!modifier.enabled);

    Ok(())
}

#[test]
fn navigation_walk_panels_and_trackball_sensitivity_follow_their_settings() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("navigation", AppWindowSnapshot::default())?;

    assert!(has_target(&mut window, navigation_page::TURNTABLE_SENSITIVITY_PATH, &mut atlas));
    assert!(!has_target(&mut window, navigation_page::WALK_SPEED_PATH, &mut atlas));

    let walking = AppWindowSnapshot::default()
        .with_value(navigation_page::WALKS_PATH, ShownValue::Flag(true))
        .with_value(navigation_page::ORBIT_METHOD_PATH, ShownValue::Text(navigation_page::TRACKBALL.to_owned()));

    window.adopt(walking);
    assert!(has_target(&mut window, navigation_page::WALK_SPEED_PATH, &mut atlas));
    assert!(has_target(&mut window, navigation_page::TRACKBALL_SENSITIVITY_PATH, &mut atlas));

    let height = target(&mut window, navigation_page::VIEW_HEIGHT_PATH, &mut atlas).ok_or("no height")?;

    assert!(!height.enabled);

    Ok(())
}

#[test]
fn system_and_save_and_load_number_rows_are_numbers() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut system = open_page(
        "system",
        AppWindowSnapshot::default().with_value(system_page::UNDO_STEPS_PATH, ShownValue::Real(32.0)),
    )?;
    let steps = target(&mut system, system_page::UNDO_STEPS_PATH, &mut atlas).ok_or("no steps")?;

    assert!(matches!(steps.action, HitAction::SetProperty { current: ShownValue::Whole(32), .. }));

    let mut save = open_page("save_and_load", AppWindowSnapshot::default())?;
    let timer = target(&mut save, save_and_load_page::AUTO_SAVE_MINUTES_PATH, &mut atlas).ok_or("no timer")?;

    assert!(!timer.enabled);

    Ok(())
}

#[test]
fn file_paths_choose_buttons_and_custom_player_row() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("file_paths", AppWindowSnapshot::default())?;
    let choose = format!("{}{}", file_paths_page::CHOOSE_OPERATOR_PREFIX, file_paths_page::FONTS_PATH);

    let found = target(&mut window, &choose, &mut atlas).ok_or("no choose")?;

    assert_eq!(click(&mut window, &found), vec![RegionCommand::RunOperator { operation: app_press(&choose) }]);
    assert!(!has_target(&mut window, file_paths_page::ANIMATION_PLAYER_PATH, &mut atlas));
    window.adopt(
        AppWindowSnapshot::default().with_value(file_paths_page::SHOWS_CUSTOM_PLAYER_PATH, ShownValue::Flag(true)),
    );
    assert!(has_target(&mut window, file_paths_page::ANIMATION_PLAYER_PATH, &mut atlas));

    Ok(())
}

fn keymap_snapshot(sections: usize, bindings_per_section: usize, filtering: bool) -> AppWindowSnapshot {
    let mut snapshot = AppWindowSnapshot::default()
        .with_value(keymap_page::FILTERING_PATH, ShownValue::Flag(filtering))
        .with_value(&format!("{}Keymap 1", keymap_page::EXPANDED_PATH_PREFIX), ShownValue::Flag(true));
    let mut listed_sections = Vec::new();

    for section in 0..sections {
        let keymap = format!("Keymap {section}");
        let bindings = (0..bindings_per_section)
            .map(|binding| entry(&format!("{keymap}/{binding}"), &format!("Operation {binding}"), "Ctrl A", true))
            .collect();

        for binding in 0..bindings_per_section {
            let path = format!("{}{keymap}/{binding}", keymap_page::ACTIVE_PATH_PREFIX);
            snapshot = snapshot.with_value(&path, ShownValue::Flag(true));
        }

        snapshot = snapshot.with_list(&format!("{}{keymap}", keymap_page::BINDINGS_LIST_PREFIX), bindings);
        listed_sections.push(entry(&keymap, &keymap, "", true));
    }

    snapshot.with_list(keymap_page::SECTIONS_LIST, listed_sections)
}

#[test]
fn keymap_sections_open_while_filtering_and_bindings_record_on_click() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("keymap", keymap_snapshot(2, 3, false))?;
    let record = format!("{}Keymap 0/1", keymap_page::RECORD_OPERATOR_PREFIX);

    assert!(!has_target(&mut window, &record, &mut atlas));
    assert!(has_target(&mut window, &format!("{}Keymap 1/1", keymap_page::RECORD_OPERATOR_PREFIX), &mut atlas));

    let open = format!("{}Keymap 0", keymap_page::OPEN_OPERATOR_PREFIX);
    let opener = target(&mut window, &open, &mut atlas).ok_or("no opener")?;

    assert_eq!(click(&mut window, &opener), vec![RegionCommand::RunOperator { operation: app_press(&open) }]);
    window.adopt(keymap_snapshot(2, 3, true));

    let found = target(&mut window, &record, &mut atlas).ok_or("no record")?;

    assert_eq!(click(&mut window, &found), vec![RegionCommand::RunOperator { operation: app_press(&record) }]);
    assert!(!has_target(&mut window, &format!("{}Keymap 0/1", keymap_page::RESET_OPERATOR_PREFIX), &mut atlas));

    Ok(())
}

#[test]
fn keymap_rows_open_the_item_menu_on_right_click() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("keymap", keymap_snapshot(1, 2, true))?;

    for prefix in [keymap_page::RECORD_OPERATOR_PREFIX, keymap_page::ACTIVE_PATH_PREFIX] {
        let control_id = format!("{prefix}Keymap 0/1");
        let found = target(&mut window, &control_id, &mut atlas).ok_or("no row control")?;
        let point = RegionPoint { x: found.rect.x + 4.0, y: found.rect.y + found.rect.height * 0.5 };
        let pressed = RegionEvent::PointerPressed {
            point,
            button: LogicalPointerButton::Secondary,
            modifiers: KeyModifiers::default(),
            clicks: 1,
        };

        let reply = window.respond(&pressed);

        assert_eq!(
            reply.commands,
            vec![RegionCommand::OpenPopup {
                popup: PopupIdentity::FormContext {
                    popup: keymap_page::ITEM_MENU_POPUP,
                    subject: control_id.to_owned()
                },
                anchor: found.rect
            }]
        );
    }

    Ok(())
}

#[test]
fn keymap_filter_is_sent_on_every_keystroke() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page(
        "keymap",
        keymap_snapshot(1, 2, false).with_value(keymap_page::QUERY_PATH, ShownValue::Text(String::new())),
    )?;
    let field = target(&mut window, keymap_page::QUERY_PATH, &mut atlas).ok_or("no filter")?;

    click(&mut window, &field);
    window.laid_out(&PAGE_VIEW, &mut atlas);

    let typed = window.respond(&RegionEvent::TextTyped { text: "vi".to_owned() });

    assert!(typed.commands.contains(&RegionCommand::SetProperty {
        field: keymap_page::QUERY_PATH.into(),
        value: ShownValue::Text("vi".to_owned()),
        gesture: None
    }));

    Ok(())
}

#[test]
fn hovering_a_preference_shows_its_tooltip() -> TestOutcome {
    let mut atlas = load_atlas()?;

    for (section, path, expected) in [
        ("viewport", viewport_page::GIZMO_SIZE_PATH, "Gizmo Size: diameter of the gizmo"),
        ("system", system_page::UNDO_STEPS_PATH, "Number of undo steps available (smaller values conserve memory)"),
        ("editing", "editing.duplicate.mesh", "Causes mesh data to be duplicated with the object"),
    ] {
        let bounded = AppWindowSnapshot::default()
            .with_value(&format!("{path}.minimum"), ShownValue::Whole(10))
            .with_value(&format!("{path}.maximum"), ShownValue::Whole(200));
        let mut window = open_page(section, bounded)?;
        let found = target(&mut window, path, &mut atlas).ok_or(format!("no {path}"))?;
        let point = RegionPoint { x: found.rect.x + found.rect.width * 0.5, y: found.rect.y + found.rect.height * 0.5 };

        window.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });

        assert_eq!(window.hovered_tooltip().as_deref(), Some(expected), "{section}: {path}");
    }

    Ok(())
}

fn median_layout_time(
    builder_section: &str,
    snapshot: &AppWindowSnapshot,
    atlas: &mut GlyphAtlas,
) -> Result<Duration, Box<dyn std::error::Error>> {
    let builder = preferences_page_form(builder_section).ok_or("no page")?;
    let mut timings = Vec::with_capacity(TIMED_RUNS);

    for run in 0..TIMED_RUNS + 5 {
        let mut region = FormRegion::from_definition(builder);

        region.adopt(snapshot.clone());

        let started = Instant::now();
        let laid = region.laid_out(&PAGE_VIEW, atlas);
        let elapsed = started.elapsed();

        assert!(!laid.draw.items.is_empty());

        if run >= 5 {
            timings.push(elapsed);
        }
    }

    timings.sort();

    Ok(timings[TIMED_RUNS / 2])
}

#[test]
fn heaviest_preferences_page_lays_out_within_a_millisecond() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let interface_choices = [
        interface_page::COLOUR_PICKER_PATH,
        interface_page::HEADER_POSITION_PATH,
        interface_page::FACTOR_DISPLAY_PATH,
        interface_page::RENDER_IN_PATH,
        interface_page::LANGUAGE_PATH,
        interface_page::DATE_FORMAT_PATH,
        interface_page::TIME_FORMAT_PATH,
    ];
    let mut interface = AppWindowSnapshot::default();

    for path in interface_choices {
        let (list, options) = choices(path, &[("A", "First"), ("B", "Second"), ("C", "Third")]);
        interface = interface.with_list(&list, options).with_value(path, ShownValue::Text("A".to_owned()));
    }

    let mut heaviest = Duration::ZERO;

    for (section, snapshot) in [
        ("interface", interface),
        ("editing", AppWindowSnapshot::default()),
        ("input", AppWindowSnapshot::default()),
        ("keymap", keymap_snapshot(12, 25, false)),
    ] {
        let median = median_layout_time(section, &snapshot, &mut atlas)?;

        println!("preferences page {section}: median layout {:.3} ms", median.as_secs_f64() * 1000.0);
        heaviest = heaviest.max(median);
    }

    assert!(heaviest < LAYOUT_BUDGET, "heaviest page took {heaviest:?}");

    Ok(())
}

#[test]
fn ranged_numbers_take_their_bounds_from_the_host() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let path = viewport_page::GIZMO_SIZE_PATH;
    let mut unbounded = open_page("viewport", AppWindowSnapshot::default())?;

    assert!(!target(&mut unbounded, path, &mut atlas).ok_or("no gizmo size")?.enabled);

    let bounded = AppWindowSnapshot::default()
        .with_value(path, ShownValue::Whole(75))
        .with_value(&format!("{path}.minimum"), ShownValue::Whole(10))
        .with_value(&format!("{path}.maximum"), ShownValue::Whole(200));
    let mut window = open_page("viewport", bounded)?;
    let found = target(&mut window, path, &mut atlas).ok_or("no gizmo size")?;
    let HitAction::SetProperty { control, .. } = &found.action else { return Err("not a property".into()) };

    assert!(found.enabled);
    assert!(matches!(
        control,
        PropertyControl::Number { minimum, maximum, .. }
            if *minimum == 10.0 && *maximum == 200.0
    ));

    Ok(())
}

#[test]
fn keymap_section_names_start_at_the_left_of_their_row() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("keymap", keymap_snapshot(2, 1, false))?;
    let opener = target(&mut window, &format!("{}Keymap 0", keymap_page::OPEN_OPERATOR_PREFIX), &mut atlas)
        .ok_or("no opener")?;
    let laid_out = window.laid_out(&PAGE_VIEW, &mut atlas);
    let name_x = laid_out
        .draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::Text(run) if run.text.ends_with("Keymap 0") => Some(run.baseline_origin.x),
            _ => None,
        })
        .ok_or("no section name")?;

    assert!(name_x - opener.rect.x < 16.0, "name at {name_x}, row starts at {}", opener.rect.x);

    Ok(())
}

const FFMPEG_DRIVER: &str = "FFMPEG";
const FFMPEG_MISSING: &str = "Needs the FFmpeg driver: FFmpeg is not installed";

fn drivers_snapshot(usable: bool, pinned: bool, confirming: bool) -> AppWindowSnapshot {
    let detail = if usable { "" } else { FFMPEG_MISSING };
    let state = if usable { "Installed" } else { "Not installed" };

    AppWindowSnapshot::default()
        .with_list(drivers_page::DRIVERS_LIST, vec![entry(FFMPEG_DRIVER, "FFmpeg", detail, usable)])
        .with_text(&format!("{}{FFMPEG_DRIVER}", drivers_page::STATE_TEXT_PREFIX), state)
        .with_text(&format!("{}{FFMPEG_DRIVER}", drivers_page::VERSION_TEXT_PREFIX), "7.1.1")
        .with_text(&format!("{}{FFMPEG_DRIVER}", drivers_page::LOCATION_TEXT_PREFIX), "/opt/homebrew/bin/ffmpeg")
        .with_text(&format!("{}{FFMPEG_DRIVER}", drivers_page::LICENCE_TEXT_PREFIX), "LGPL-2.1-or-later")
        .with_value(&format!("{}{FFMPEG_DRIVER}", drivers_page::PINNED_PATH_PREFIX), ShownValue::Flag(pinned))
        .with_value(&format!("{}{FFMPEG_DRIVER}", drivers_page::CONFIRMING_PATH_PREFIX), ShownValue::Flag(confirming))
        .with_value(
            &format!("{}{FFMPEG_DRIVER}", drivers_page::SOURCE_URL_PATH_PREFIX),
            ShownValue::Text("https://ffmpeg.org/releases/pinned.tar.xz".to_owned()),
        )
}

fn drawn_texts(window: &mut AppWindow, atlas: &mut GlyphAtlas) -> Vec<String> {
    use melyth_interface_draw::draw_list::DrawItem;

    window
        .laid_out(&PAGE_VIEW, atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.text.clone()),
            DrawItem::StyledText(styled) => Some(styled.run.text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_drivers_page_states_each_driver_s_status_version_location_and_licence() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("drivers", drivers_snapshot(true, false, false))?;
    let drawn = drawn_texts(&mut window, &mut atlas).join(" ");

    assert!(drawn.contains("FFmpeg"), "{drawn}");
    assert!(drawn.contains("Installed") && drawn.contains("7.1.1"), "{drawn}");
    assert!(drawn.contains("/opt/homebrew/bin/ffmpeg") && drawn.contains("LGPL-2.1-or-later"), "{drawn}");
    assert!(has_target(&mut window, drivers_page::REFRESH_OPERATOR, &mut atlas));

    Ok(())
}

#[test]
fn a_missing_driver_opens_its_install_source_and_says_why_it_is_needed() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("drivers", drivers_snapshot(false, false, false))?;
    let install = format!("{}{FFMPEG_DRIVER}", drivers_page::INSTALL_OPERATOR_PREFIX);
    let instructions = format!("{}{FFMPEG_DRIVER}", drivers_page::INSTRUCTIONS_OPERATOR_PREFIX);
    let drawn = drawn_texts(&mut window, &mut atlas).join(" ");

    assert!(drawn.contains("FFmpeg is not installed"), "{drawn}");
    assert!(drawn.contains("Not installed"), "{drawn}");
    assert_eq!(target(&mut window, &install, &mut atlas).map(|found| found.enabled), Some(false));
    assert!(has_target(&mut window, &instructions, &mut atlas));

    Ok(())
}

#[test]
fn install_asks_before_it_downloads_a_pinned_build() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("drivers", drivers_snapshot(false, true, false))?;
    let install = format!("{}{FFMPEG_DRIVER}", drivers_page::INSTALL_OPERATOR_PREFIX);
    let confirmed = format!("{}{FFMPEG_DRIVER}", drivers_page::INSTALL_CONFIRMED_OPERATOR_PREFIX);
    let found = target(&mut window, &install, &mut atlas).ok_or("no install")?;

    assert!(found.enabled);
    assert!(!has_target(&mut window, &confirmed, &mut atlas), "it downloads before asking");
    assert_eq!(click(&mut window, &found), vec![RegionCommand::RunOperator { operation: app_press(&install) }]);

    window.adopt(drivers_snapshot(false, true, true));

    assert!(has_target(&mut window, &confirmed, &mut atlas));
    assert!(has_target(
        &mut window,
        &format!("{}{FFMPEG_DRIVER}", drivers_page::INSTALL_CANCELLED_OPERATOR_PREFIX),
        &mut atlas
    ));

    Ok(())
}

#[test]
fn remove_and_uninstall_wait_for_a_chosen_location_and_melyth_s_own_copy() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("drivers", drivers_snapshot(true, false, false))?;
    let remove = format!("{}{FFMPEG_DRIVER}", drivers_page::REMOVE_OPERATOR_PREFIX);
    let uninstall = format!("{}{FFMPEG_DRIVER}", drivers_page::UNINSTALL_OPERATOR_PREFIX);

    assert_eq!(target(&mut window, &remove, &mut atlas).map(|found| found.enabled), Some(false));
    assert_eq!(target(&mut window, &uninstall, &mut atlas).map(|found| found.enabled), Some(false));

    window.adopt(
        drivers_snapshot(true, false, false)
            .with_value(&format!("{}{FFMPEG_DRIVER}", drivers_page::LOCATED_PATH_PREFIX), ShownValue::Flag(true))
            .with_value(&format!("{}{FFMPEG_DRIVER}", drivers_page::MELYTH_COPY_PATH_PREFIX), ShownValue::Flag(true)),
    );

    assert_eq!(target(&mut window, &remove, &mut atlas).map(|found| found.enabled), Some(true));
    assert_eq!(target(&mut window, &uninstall, &mut atlas).map(|found| found.enabled), Some(true));
    assert!(has_target(&mut window, &format!("{}{FFMPEG_DRIVER}", drivers_page::LOCATE_OPERATOR_PREFIX), &mut atlas));

    Ok(())
}
