use std::time::{Duration, Instant};

use melyth_foundation::part_workers::prepare_parts_off_thread;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};

const WINDOW_WIDTH_POINTS: f32 = 1400.0;
const WINDOW_HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;
const PREPARE_WAIT: Duration = Duration::from_secs(10);
const COMPOSES_AFTER_SETTLING: usize = 20;

fn area(id: i64, editor: ScreenEditor) -> ScreenAreaTree {
    ScreenAreaTree::Area { id, editor }
}

fn four_areas() -> ScreenAreaTree {
    let left = ScreenAreaTree::Split {
        id: 5,
        direction: SplitDirection::Stacked,
        fraction: 0.85,
        first: Box::new(area(1, ScreenEditor::Viewport)),
        second: Box::new(area(2, ScreenEditor::Timeline)),
    };
    let right = ScreenAreaTree::Split {
        id: 6,
        direction: SplitDirection::Stacked,
        fraction: 0.35,
        first: Box::new(area(3, ScreenEditor::Outliner { display: "view_layer".to_owned() })),
        second: Box::new(area(4, ScreenEditor::Properties { tab: "object".to_owned() })),
    };

    ScreenAreaTree::Split {
        id: 7,
        direction: SplitDirection::SideBySide,
        fraction: 0.8,
        first: Box::new(left),
        second: Box::new(right),
    }
}

fn any_preparing(screen: &InterfaceScreen) -> bool {
    screen.every_shown_area().any(|shown| shown.part_work().is_preparing())
}

#[test]
fn a_window_composed_without_presenting_stops_preparing() {
    prepare_parts_off_thread();

    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, PIXELS_PER_POINT)
        .unwrap_or_else(|error| panic!("the interface font reads: {error}"));
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);
    let started = Instant::now();

    screen.show("layout", Some(four_areas()));
    screen.composed(&mut atlas);

    while any_preparing(&screen) {
        assert!(started.elapsed() < PREPARE_WAIT, "the parts never finished preparing in a composed window");
        std::thread::sleep(Duration::from_millis(2));
        screen.composed(&mut atlas);
    }

    let prepared: Vec<u32> = screen.every_shown_area().map(|shown| shown.part_work().prepared_region_count()).collect();

    for _ in 0..COMPOSES_AFTER_SETTLING {
        screen.composed(&mut atlas);

        assert!(!any_preparing(&screen), "a settled area asked its part again although nothing changed");
    }

    let after: Vec<u32> = screen.every_shown_area().map(|shown| shown.part_work().prepared_region_count()).collect();

    assert_eq!(after, prepared, "an unchanged area was prepared again");
}
