use std::time::{Duration, Instant};

use melyth_engine_library as _;

use melyth_app::interface_component::{InterfaceComponent, PaintContext};
use melyth_app::window_screen::{WindowProperties, WindowScreen};
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_theme::reference_themes::reference_theme;
use melyth_foundation::interface_theme::theme_choice::ThemeShade;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;

const WINDOW_WIDTH_POINTS: f32 = 1440.0;
const WINDOW_HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;
const ROUNDS: usize = 21;
const DRAW_BUDGET: Duration = Duration::from_millis(2);

fn median_draw(shown: &WindowProperties, context: &mut PaintContext) -> Duration {
    let frame = PointRect::new(0.0, 0.0, WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS);
    let mut timings: Vec<Duration> = (0..ROUNDS)
        .map(|_| {
            let started = Instant::now();
            let laid = WindowScreen::laid_out(shown, frame, context);
            let mut list = DrawList::default();

            WindowScreen::painted(shown, &laid, context, &mut list);
            assert!(!list.items.is_empty());

            started.elapsed()
        })
        .collect();

    timings.sort();

    timings[ROUNDS / 2]
}

#[test]
fn a_whole_window_draws_inside_the_budget() {
    let theme = reference_theme(ThemeShade::Dark);
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, PIXELS_PER_POINT).expect("the interface font reads");
    let mut context = PaintContext { theme: &theme, atlas: &mut atlas, pixels_per_point: PIXELS_PER_POINT };
    let shown = WindowScreen::states().remove(0).properties;
    let median = median_draw(&shown, &mut context);

    println!("whole window median draw {:.3} ms", median.as_secs_f64() * 1000.0);

    assert!(median <= DRAW_BUDGET, "a whole window draw took {median:?}, over the {DRAW_BUDGET:?} budget");
}
