use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::app_windows::app_window::AppWindow;
use melyth_interface::app_windows::app_window_reply::CLOSE_WINDOW_OPERATOR;
use melyth_interface::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use melyth_interface::app_windows::command_search_region::{QUERY_PATH, RESULTS_LIST};
use melyth_interface::app_windows::preferences_pages::general_page::{CONTROL_ENABLED_PATH, SHOW_MELYTH_TOOLS_PATH};
use melyth_interface::app_windows::preferences_sections::PREFERENCES_SECTIONS;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;

fn app_press(id: &str) -> PressedOperation {
    PressedOperation::parsed(id).unwrap_or_else(|| panic!("{id} names no operation"))
}

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    Ok(GlyphAtlas::new(&std::fs::read(SYSTEM_FONT_PATH)?, 2.0)?)
}

fn view(width_points: f32, height_points: f32) -> RegionView {
    RegionView { width_points, height_points, scroll_y_points: 0.0 }
}

fn centre_of(target: &HitTarget) -> RegionPoint {
    RegionPoint { x: target.rect.x + target.rect.width * 0.5, y: target.rect.y + target.rect.height * 0.5 }
}

fn click(window: &mut AppWindow, point: RegionPoint) -> Vec<RegionCommand> {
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

fn target_with(
    window: &mut AppWindow,
    control_id: &str,
    shown: &RegionView,
    atlas: &mut GlyphAtlas,
) -> Option<HitTarget> {
    window.laid_out(shown, atlas).hits.targets.iter().find(|target| target.control_id == control_id).cloned()
}

#[test]
fn unknown_window_is_refused_with_its_kind() {
    let refused = AppWindow::open("no_such_window").err().map(|error| error.kind());

    assert_eq!(refused, Some("unknown_window"));
}

#[test]
fn a_snapshot_answers_its_values_texts_and_lists() {
    let mut snapshot = AppWindowSnapshot::default();

    snapshot.values.insert("a".to_owned(), ShownValue::Flag(true));
    snapshot.values.insert("b".to_owned(), ShownValue::Whole(2));
    snapshot.values.insert("c".to_owned(), ShownValue::Real(0.5));
    snapshot.values.insert("d".to_owned(), ShownValue::Text("x".to_owned()));
    snapshot.texts.insert("t".to_owned(), "hello".to_owned());
    snapshot.lists.insert(
        "l".to_owned(),
        vec![ListedEntry { id: "1".to_owned(), label: "One".to_owned(), enabled: true, ..ListedEntry::default() }]
            .into(),
    );

    assert!(snapshot.flag("a"));
    assert_eq!(snapshot.number("b"), Some(2.0));
    assert_eq!(snapshot.number("c"), Some(0.5));
    assert_eq!(snapshot.choice("d"), "x");
    assert_eq!(snapshot.text("t"), "hello");
    assert_eq!(snapshot.list("l").len(), 1);
}

#[test]
fn preferences_toggle_sends_a_set_command_and_shows_the_new_value() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = AppWindow::open("preferences")?;
    let shown = view(720.0, 600.0);

    window.adopt(AppWindowSnapshot::default().with_value(SHOW_MELYTH_TOOLS_PATH, ShownValue::Flag(false)));

    let toggle = target_with(&mut window, SHOW_MELYTH_TOOLS_PATH, &shown, &mut atlas).ok_or("no toggle")?;

    assert!(toggle.rect.x > 150.0, "the page sits right of the section list");

    let commands = click(&mut window, centre_of(&toggle));

    assert_eq!(
        commands,
        vec![RegionCommand::SetProperty {
            field: SHOW_MELYTH_TOOLS_PATH.to_owned().into(),
            value: ShownValue::Flag(true),
            gesture: None
        }]
    );

    Ok(())
}

#[test]
fn preferences_ai_client_rows_follow_the_control_switch() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let shown = view(720.0, 2000.0);
    let mut window = AppWindow::preferences_page("general")?;

    window.adopt(AppWindowSnapshot::default());
    assert!(target_with(&mut window, "general.clients_edit", &shown, &mut atlas).is_none());
    window.adopt(AppWindowSnapshot::default().with_value(CONTROL_ENABLED_PATH, ShownValue::Flag(true)));
    assert!(target_with(&mut window, "general.clients_edit", &shown, &mut atlas).is_some());

    Ok(())
}

#[test]
fn a_preferences_section_is_choosable_only_once_it_is_built() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let shown = view(720.0, 600.0);
    let mut window = AppWindow::open("preferences")?;

    window.adopt(AppWindowSnapshot::default());

    for section in PREFERENCES_SECTIONS.iter() {
        let id = format!("preferences.section.{}", section.id);
        let row = target_with(&mut window, &id, &shown, &mut atlas).ok_or("no section")?;
        let built = section.arrives.is_none();

        assert_eq!(row.enabled, built, "{id} is enabled only while it is built");

        if !built {
            assert!(click(&mut window, centre_of(&row)).is_empty(), "{id} arrives later, so it cannot be chosen");
        }
    }

    Ok(())
}

fn search_snapshot(query: &str) -> AppWindowSnapshot {
    let results = ["Add Cube", "Add Sphere", "Delete"]
        .iter()
        .enumerate()
        .map(|(index, label)| ListedEntry {
            id: index.to_string(),
            label: (*label).to_owned(),
            detail: String::new(),
            enabled: true,
            picture: 0,
        })
        .collect();

    AppWindowSnapshot::default()
        .with_value(QUERY_PATH, ShownValue::Text(query.to_owned()))
        .with_list(RESULTS_LIST, results)
}

#[test]
fn command_search_types_moves_and_runs_the_chosen_result() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let shown = view(480.0, 400.0);
    let mut window = AppWindow::open("command_search")?;

    window.adopt(search_snapshot(""));

    let typed = window.respond(&RegionEvent::TextTyped { text: "ad".to_owned() });

    assert_eq!(
        typed.commands,
        vec![RegionCommand::SetProperty {
            field: QUERY_PATH.to_owned().into(),
            value: ShownValue::Text("ad".to_owned()),
            gesture: None
        }]
    );
    window.adopt(search_snapshot("ad"));
    window.respond(&RegionEvent::KeyPressed { key: "down".to_owned(), modifiers: KeyModifiers::default() });

    let ran = window.respond(&RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: KeyModifiers::default() });

    assert_eq!(ran.commands, vec![RegionCommand::RunOperator { operation: app_press("search.result.1") }]);

    let closed =
        window.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: KeyModifiers::default() });

    assert_eq!(closed.commands, vec![RegionCommand::RunOperator { operation: app_press(CLOSE_WINDOW_OPERATOR) }]);

    let row = target_with(&mut window, "search.result.2", &shown, &mut atlas).ok_or("no row")?;

    assert!(matches!(row.action, HitAction::RunOperator { .. }));

    Ok(())
}

#[test]
fn a_dialog_window_shows_its_options_with_cancel_and_the_action() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = AppWindow::open("dialog.import.obj")?;
    let shown = view(360.0, 600.0);

    let mut action_named = AppWindowSnapshot::default();

    action_named.texts.insert("dialog.action".to_owned(), "Import OBJ".to_owned());
    window.adopt(action_named);

    let action = target_with(&mut window, "dialog.confirm", &shown, &mut atlas).ok_or("no action button")?;
    let cancel = target_with(&mut window, "dialog.cancel", &shown, &mut atlas).ok_or("no cancel button")?;
    let returned =
        window.respond(&RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: KeyModifiers::default() });

    assert!(cancel.rect.max_x() <= action.rect.x);
    assert!(
        click(&mut window, centre_of(&action))
            .contains(&RegionCommand::RunOperator { operation: app_press("dialog.confirm") })
    );
    assert!(returned.commands.contains(&RegionCommand::RunOperator { operation: app_press("dialog.confirm") }));

    Ok(())
}

#[test]
fn choosing_a_preferences_section_tells_the_host_which_page_is_shown() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let shown = view(720.0, 600.0);
    let mut window = AppWindow::open("preferences")?;

    window.adopt(AppWindowSnapshot::default());

    let keymap = target_with(&mut window, "preferences.section.keymap", &shown, &mut atlas).ok_or("no section")?;
    let commands = click(&mut window, centre_of(&keymap));

    assert!(
        commands.iter().any(|command| matches!(
            command,
            RegionCommand::RunOperator { operation } if operation.control_id() == "preferences.section.keymap"
        )),
        "the host is told which section is shown: {commands:?}"
    );

    Ok(())
}

#[test]
fn the_preferences_sidebar_lists_the_reference_s_sections_and_melyth_s_drivers_in_its_groups() -> TestOutcome {
    let titles: Vec<&str> = PREFERENCES_SECTIONS.iter().map(|section| section.title).collect();

    assert_eq!(
        titles,
        [
            "General",
            "Interface",
            "Viewport",
            "Lights",
            "Editing",
            "Animation",
            "Get Extensions",
            "Add-ons",
            "Themes",
            "Input",
            "Navigation",
            "Keymap",
            "System",
            "Drivers",
            "Save & Load",
            "File Paths",
            "Experimental",
        ]
    );

    let grouped: Vec<&str> =
        PREFERENCES_SECTIONS.iter().filter(|section| section.starts_group).map(|section| section.title).collect();

    assert_eq!(
        grouped,
        ["Interface", "Get Extensions", "Add-ons", "Input", "System", "Experimental"],
        "rna_userdef.cc:49-58 separates Get Extensions from the Add-ons and Themes pair"
    );

    Ok(())
}
