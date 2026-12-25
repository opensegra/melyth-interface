use std::collections::HashSet;

use melyth_actions::keymap_requests::keymap_spaces::KeymapSpaces;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::melyth_screen_tool_keys::polled_keymaps;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WINDOW_WIDTH_POINTS: f32 = 1512.0;
const WINDOW_HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;
const VIEWPORT_AREA: i64 = 1;
const IMAGE_AREA: i64 = 4;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

const MASK_POLL_CASES: [(i64, Option<ImageEditorMode>, bool); 4] = [
    (IMAGE_AREA, None, false),
    (IMAGE_AREA, Some(ImageEditorMode::Paint), false),
    (IMAGE_AREA, Some(ImageEditorMode::Mask), true),
    (VIEWPORT_AREA, None, true),
];

fn image_beside_viewport() -> ScreenAreaTree {
    ScreenAreaTree::Split {
        id: 7,
        direction: SplitDirection::SideBySide,
        fraction: 0.6,
        first: Box::new(ScreenAreaTree::Area { id: VIEWPORT_AREA, editor: ScreenEditor::Viewport }),
        second: Box::new(ScreenAreaTree::Area { id: IMAGE_AREA, editor: ScreenEditor::Image { uv: false } }),
    }
}

fn hovered_screen(area_id: i64, mode: Option<ImageEditorMode>) -> Result<InterfaceScreen, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?;
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.show("full", Some(image_beside_viewport()));
    screen.composed(&mut atlas);

    if let Some(image) =
        screen.area_mut(IMAGE_AREA).and_then(|area| typed_part_mut::<ImageEditorRegion>(area.region_mut()))
    {
        image.settings.chosen_mode = mode;
    }

    let rect = screen.area_mut(area_id).map(|found| found.content).ok_or("no such area")?;
    let point = RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height };

    screen.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });

    Ok(screen)
}

#[test]
fn mask_editing_keys_answer_over_an_image_editor_only_in_mask_mode() -> TestOutcome {
    for (area_id, mode, kept) in MASK_POLL_CASES {
        let screen = hovered_screen(area_id, mode)?;
        let named: HashSet<String> = KeymapSpaces::keymaps_of_space("IMAGE_EDITOR").into_iter().collect();
        let live = polled_keymaps(named, &screen);

        assert_eq!(screen.hovered_area(), Some(area_id));
        assert_eq!(
            live.contains(KeymapSpaces::MASK_EDITING_KEYMAP),
            kept,
            "area {area_id} in {mode:?}: ED_maskedit_poll is the Mask Editing keymap's poll (mask_edit.cc:29-43, :167) \
             and passes in an image editor only in Mask mode (image_edit.cc:506-514)"
        );
    }

    Ok(())
}
