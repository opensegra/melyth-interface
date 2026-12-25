use melyth_interface_draw::draw_list::DrawItem;
use melyth_foundation::interface_theme::drawn_theme::draw_with;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
use melyth_interface::screen::window_frames::{
    INSPECTOR_OUTLINER_AREA, INSPECTOR_PROPERTIES_AREA, STATUS_BAR_AREA, TOP_BAR_AREA, WORKSPACE_SIDEBAR_AREA,
    WindowChrome,
};

use crate::drawn_shade_lock::hold_the_drawn_shade;
use melyth_foundation::interface_theme::theme_choice::{ThemeChoice, ThemeShade};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WINDOW_WIDTH_POINTS: f32 = 1512.0;
const WINDOW_HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;
const MISSING_AREA: &str = "the window chrome is missing an area";

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?)
}

fn whole_window_chrome() -> WindowChrome {
    WindowChrome {
        shows_top_bar: true,
        shows_sidebar: true,
        shows_inspector: true,
        shows_status_bar: true,
        ..WindowChrome::default()
    }
}

fn layout_tree() -> ScreenAreaTree {
    ScreenAreaTree::Split {
        id: 4,
        direction: SplitDirection::Stacked,
        fraction: 0.925,
        first: Box::new(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }),
        second: Box::new(ScreenAreaTree::Area { id: 2, editor: ScreenEditor::Timeline }),
    }
}

fn whole_window(atlas: &mut GlyphAtlas) -> InterfaceScreen {
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.set_chrome(whole_window_chrome());
    screen.adopt_workspace("layout", layout_tree(), true);
    screen.show("layout", None);
    screen.composed(atlas);
    screen.note_painted();

    screen
}

fn drawn_chrome(screen: &InterfaceScreen) -> Vec<(i64, Vec<DrawItem>)> {
    screen.window_areas().iter().map(|area| (area.id, area.drawn_items().to_vec())).collect()
}

fn items_of(chrome: &[(i64, Vec<DrawItem>)], area_id: i64) -> Option<&Vec<DrawItem>> {
    chrome.iter().find(|(id, _)| *id == area_id).map(|(_, items)| items)
}

#[test]
fn a_theme_change_makes_the_window_bars_the_sidebar_and_the_inspector_forget_what_they_painted() -> TestOutcome {
    let _held_shade = hold_the_drawn_shade();
    let mut atlas = load_system_atlas()?;
    let mut screen = whole_window(&mut atlas);
    let chrome_areas =
        [TOP_BAR_AREA, STATUS_BAR_AREA, WORKSPACE_SIDEBAR_AREA, INSPECTOR_OUTLINER_AREA, INSPECTOR_PROPERTIES_AREA];
    let dark_chrome = drawn_chrome(&screen);

    for area_id in chrome_areas {
        let items = items_of(&dark_chrome, area_id).ok_or(MISSING_AREA)?;

        assert!(!items.is_empty(), "window area {area_id} painted something in the dark theme");
    }

    assert!(draw_with(ThemeChoice::Light, ThemeShade::Dark), "the light theme is a change");

    screen.forget_painting();

    for area_id in chrome_areas {
        let area = screen.window_areas().iter().find(|area| area.id == area_id).ok_or(MISSING_AREA)?;

        assert!(area.needs_paint(), "window area {area_id} asks to be painted again after the theme change");
    }

    screen.composed(&mut atlas);
    screen.note_painted();

    let light_chrome = drawn_chrome(&screen);

    for area_id in [TOP_BAR_AREA, INSPECTOR_PROPERTIES_AREA] {
        let dark_items = items_of(&dark_chrome, area_id).ok_or(MISSING_AREA)?;
        let light_items = items_of(&light_chrome, area_id).ok_or(MISSING_AREA)?;

        assert_ne!(dark_items, light_items, "window area {area_id} holds no colour of the earlier shade");
    }

    draw_with(ThemeChoice::Dark, ThemeShade::Dark);

    Ok(())
}
