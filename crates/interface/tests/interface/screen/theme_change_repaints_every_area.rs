use melyth_interface_draw::draw_list::DrawItem;
use melyth_foundation::interface_theme::drawn_theme::draw_with;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};

use crate::drawn_shade_lock::hold_the_drawn_shade;
use melyth_foundation::interface_theme::theme_choice::{ThemeChoice, ThemeShade};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WINDOW_WIDTH_POINTS: f32 = 1512.0;
const WINDOW_HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?)
}

fn workspace_tree() -> ScreenAreaTree {
    ScreenAreaTree::Split {
        id: 7,
        direction: SplitDirection::SideBySide,
        fraction: 0.8,
        first: Box::new(ScreenAreaTree::Split {
            id: 5,
            direction: SplitDirection::Stacked,
            fraction: 0.85,
            first: Box::new(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }),
            second: Box::new(ScreenAreaTree::Area { id: 2, editor: ScreenEditor::Timeline }),
        }),
        second: Box::new(ScreenAreaTree::Split {
            id: 6,
            direction: SplitDirection::Stacked,
            fraction: 0.35,
            first: Box::new(ScreenAreaTree::Area {
                id: 3,
                editor: ScreenEditor::Outliner { display: "view_layer".to_owned() },
            }),
            second: Box::new(ScreenAreaTree::Area {
                id: 4,
                editor: ScreenEditor::Properties { tab: "render".to_owned() },
            }),
        }),
    }
}

fn other_tree() -> ScreenAreaTree {
    ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Outliner { display: "view_layer".to_owned() } }
}

fn painted_items(screen: &mut InterfaceScreen, atlas: &mut GlyphAtlas) -> Vec<DrawItem> {
    let items = screen.composed(atlas).map(|list| list.items.clone()).unwrap_or_default();

    screen.note_painted();

    items
}

#[test]
fn a_theme_change_draws_every_area_of_every_workspace_again() -> TestOutcome {
    let _held_shade = hold_the_drawn_shade();
    let mut atlas = load_system_atlas()?;
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    draw_with(ThemeChoice::Dark, ThemeShade::Dark);
    screen.show("other", Some(other_tree()));

    let dark_other = painted_items(&mut screen, &mut atlas);

    screen.show("full", Some(workspace_tree()));

    let dark_full = painted_items(&mut screen, &mut atlas);

    assert!(!dark_full.is_empty(), "the workspace draws something in the dark theme");
    assert!(draw_with(ThemeChoice::Light, ThemeShade::Dark), "the light theme is a change");

    screen.forget_painting();

    let light_full = painted_items(&mut screen, &mut atlas);

    assert_ne!(dark_full, light_full, "the shown workspace is drawn again in the light theme");

    screen.show("other", None);

    let light_other = painted_items(&mut screen, &mut atlas);

    assert_ne!(dark_other, light_other, "a workspace that was not shown is drawn again too");

    draw_with(ThemeChoice::Dark, ThemeShade::Dark);

    Ok(())
}
