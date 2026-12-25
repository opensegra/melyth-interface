use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::started_engine_host;
use std::time::{Duration, Instant};

use melyth_engine_library as _;

use melyth_app::engine_properties::PropertiesPreparation;
use melyth_app::interface_component::{InterfaceComponent, PaintContext};
use melyth_app::region_screen::RegionScreen;
use melyth_foundation::interface_theme::reference_themes::reference_theme;
use melyth_foundation::interface_theme::theme_choice::ThemeShade;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::PointRect;

const WIDTH_POINTS: f32 = 300.0;
const HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;
const ROUNDS: usize = 21;
const INTERACTION_BUDGET: Duration = Duration::from_millis(1);

#[test]
fn switching_the_properties_tab_stays_inside_the_interaction_budget() {
    let tabs = ["object", "render"];
    let theme = reference_theme(ThemeShade::Dark);
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, PIXELS_PER_POINT).expect("the interface font reads");

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let mut preparation = PropertiesPreparation::sized(WIDTH_POINTS, HEIGHT_POINTS);
    let frame = PointRect::new(0.0, 0.0, WIDTH_POINTS, HEIGHT_POINTS);
    let mut timings: Vec<Duration> = (0..ROUNDS)
        .map(|round| {
            let started = Instant::now();

            preparation.refreshed(&mut melyth, tabs[round % 2], &mut atlas);

            let shown = preparation.prepared().clone();
            let theme = &theme;
            let mut context = PaintContext { theme, atlas: &mut atlas, pixels_per_point: PIXELS_PER_POINT };
            let laid = RegionScreen::laid_out(&shown, frame, &mut context);
            let mut list = DrawList::default();

            RegionScreen::painted(&shown, &laid, &mut context, &mut list);
            assert!(!list.items.is_empty());

            started.elapsed()
        })
        .collect();

    timings.sort();

    let median = timings[ROUNDS / 2];

    println!("properties tab median {:.3} ms", median.as_secs_f64() * 1000.0);

    assert!(median <= INTERACTION_BUDGET, "a properties tab switch took {median:?}, over {INTERACTION_BUDGET:?}");
}
