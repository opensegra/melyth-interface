use std::time::{Duration, Instant};

use melyth_foundation::part_workers::prepare_parts_off_thread;
use melyth_interface::components::widget_mark::WidgetMark;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::hit_path::region_event::RegionEvent;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::paint_group::area_widget_group_id;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};

const WINDOW_WIDTH_POINTS: f32 = 1200.0;
const WINDOW_HEIGHT_POINTS: f32 = 800.0;
const PIXELS_PER_POINT: f32 = 2.0;
const VIEWPORT_AREA: i64 = 1;
const PREPARE_WAIT: Duration = Duration::from_secs(10);

fn settled(screen: &mut InterfaceScreen, atlas: &mut GlyphAtlas) {
    let started = Instant::now();

    loop {
        screen.painted_groups(atlas);
        screen.note_painted();

        let Some(area) = screen.shown_area(VIEWPORT_AREA) else { panic!("the viewport area is shown") };

        if area.widget_tree().is_built() && !area.part_work().is_preparing() && !screen.needs_paint() {
            return;
        }

        assert!(
            started.elapsed() < PREPARE_WAIT,
            "the viewport part never finished preparing ({} restarts)",
            area.part_work().restarts()
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn marks_of(screen: &InterfaceScreen) -> Vec<Vec<WidgetMark>> {
    let tree = screen.window_tree().tree();
    let Some(area) = screen.shown_area(VIEWPORT_AREA) else { panic!("the viewport area is shown") };

    area.widget_tree().widgets().iter().map(|widget| tree.instances_of(widget.node().index).to_vec()).collect()
}

#[test]
fn an_area_whose_part_is_preparing_keeps_its_last_widgets() {
    prepare_parts_off_thread();

    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, PIXELS_PER_POINT)
        .unwrap_or_else(|error| panic!("the interface font reads: {error}"));
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.show("layout", Some(ScreenAreaTree::Area { id: VIEWPORT_AREA, editor: ScreenEditor::Viewport }));
    settled(&mut screen, &mut atlas);

    let shown = screen.shown_area(VIEWPORT_AREA).expect("the viewport area is shown");
    let widgets_before = shown.widget_tree().widgets().to_vec();
    let decorations = shown.widget_tree().regions().count();
    let marks_before = marks_of(&screen);

    assert!(widgets_before.len() > decorations, "the viewport shows controls besides its region decorations");

    screen.respond(&RegionEvent::Resized {
        width_points: WINDOW_WIDTH_POINTS - 40.0,
        height_points: WINDOW_HEIGHT_POINTS - 40.0,
        pixels_per_point: PIXELS_PER_POINT,
    });

    let paint = screen.painted_groups(&mut atlas);
    let preparing = screen.shown_area(VIEWPORT_AREA).expect("the viewport area is shown");

    assert!(preparing.part_work().is_preparing(), "the resize did not ask the part to prepare");
    assert_eq!(preparing.widget_tree().widgets(), widgets_before.as_slice(), "the area emptied while preparing");

    assert_eq!(marks_of(&screen), marks_before, "a widget's painted marks changed before its part prepared");

    for index in 0..widgets_before.len() {
        let id = area_widget_group_id(VIEWPORT_AREA, index);

        assert!(paint.shown.contains(&id), "widget {index} left the frame while its part prepared");
    }

    settled(&mut screen, &mut atlas);
}
