use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::preferences_area::PreferencesArea;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};

const WINDOW_WIDTH_POINTS: f32 = 800.0;
const WINDOW_HEIGHT_POINTS: f32 = 600.0;
const PIXELS_PER_POINT: f32 = 2.0;
const PANEL_AREA: i64 = 1;

fn shown_preferences() -> InterfaceScreen {
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.show("preferences", Some(ScreenAreaTree::Area { id: PANEL_AREA, editor: ScreenEditor::Preferences }));

    screen
}

fn shows_header(screen: &InterfaceScreen) -> Vec<bool> {
    screen
        .every_shown_area()
        .filter_map(|area| area.typed_region::<PreferencesArea>())
        .map(PreferencesArea::shows_header)
        .collect()
}

#[test]
fn a_preferences_area_shows_its_header_in_the_main_window() {
    let screen = shown_preferences();

    assert_eq!(shows_header(&screen), vec![true]);
}

#[test]
fn a_panel_window_hides_the_editor_switcher_header() {
    let mut screen = shown_preferences();

    screen.hide_area_headers();

    assert_eq!(shows_header(&screen), vec![false]);
}
