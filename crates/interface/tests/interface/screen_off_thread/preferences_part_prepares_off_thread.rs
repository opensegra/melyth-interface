use std::time::{Duration, Instant};

use melyth_foundation::part_workers::prepare_parts_off_thread;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::preferences_area::PreferencesArea;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};

const WINDOW_WIDTH_POINTS: f32 = 900.0;
const WINDOW_HEIGHT_POINTS: f32 = 600.0;
const PIXELS_PER_POINT: f32 = 2.0;
const PREFERENCES_AREA: i64 = 1;
const PREPARE_WAIT: Duration = Duration::from_secs(10);

fn settled(screen: &mut InterfaceScreen, atlas: &mut GlyphAtlas) {
    let started = Instant::now();

    loop {
        screen.painted_groups(atlas);
        screen.note_painted();

        let Some(area) = screen.shown_area(PREFERENCES_AREA) else { panic!("the preferences area is shown") };

        if area.widget_tree().is_built() && !area.part_work().is_preparing() && !screen.needs_paint() {
            return;
        }

        assert!(started.elapsed() < PREPARE_WAIT, "the preferences part never finished preparing");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn the_preferences_part_prepares_its_regions_off_the_main_thread() {
    prepare_parts_off_thread();

    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, PIXELS_PER_POINT)
        .unwrap_or_else(|error| panic!("the interface font reads: {error}"));
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.show("preferences", Some(ScreenAreaTree::Area { id: PREFERENCES_AREA, editor: ScreenEditor::Preferences }));
    settled(&mut screen, &mut atlas);

    let area = screen.shown_area(PREFERENCES_AREA).unwrap_or_else(|| panic!("the preferences area is shown"));
    let preferences =
        area.typed_region::<PreferencesArea>().unwrap_or_else(|| panic!("the area holds the preferences part"));
    let rects = preferences.region_rects();
    let drawn: Vec<RegionType> = preferences.sectioned_tree().drawn_sections().map(|(region, _)| region).collect();

    assert!(area.part_work().prepared_region_count() >= 1, "the part was never prepared on its worker");
    assert!(rects.header.is_some() && rects.navigation.is_some() && rects.window.is_some());
    assert!(rects.execute.is_none(), "the execute region stays closed while the header shows");
    assert!(drawn.contains(&RegionType::Ui) && drawn.contains(&RegionType::Window));
}
