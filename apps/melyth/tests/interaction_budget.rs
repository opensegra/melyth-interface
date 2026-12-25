use std::time::{Duration, Instant};

use melyth_engine_library as _;

use melyth_app::component_shot::offscreen_surface;
use melyth_app::interface_session::InterfaceSession;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};

const WIDTH_POINTS: f32 = 1440.0;
const HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;
const ROUNDS: usize = 21;
const INTERACTION_BUDGET: Duration = Duration::from_millis(1);

fn area(id: i64, editor: ScreenEditor) -> ScreenAreaTree {
    ScreenAreaTree::Area { id, editor }
}

fn split(id: i64, fraction: f32, first: ScreenAreaTree, second: ScreenAreaTree) -> ScreenAreaTree {
    ScreenAreaTree::Split {
        id,
        direction: SplitDirection::SideBySide,
        fraction,
        first: Box::new(first),
        second: Box::new(second),
    }
}

fn layout_tree() -> ScreenAreaTree {
    split(7, 0.78, area(1, ScreenEditor::Viewport), area(4, ScreenEditor::Properties { tab: "render".to_owned() }))
}

fn shading_tree() -> ScreenAreaTree {
    split(8, 0.6, area(2, ScreenEditor::Timeline), area(3, ScreenEditor::Outliner { display: "view_layer".to_owned() }))
}

fn started() -> Option<InterfaceSession> {
    let (surface, _layer) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT)
        .expect("the interface font reads");

    session.show_workspace("layout", Some(layout_tree()));
    session.refreshed_areas();
    session.composed_items();
    session.note_painted();
    session.show_workspace("shading", Some(shading_tree()));
    session.refreshed_areas();
    session.composed_items();
    session.note_painted();

    Some(session)
}

fn median(mut timings: Vec<Duration>) -> Duration {
    timings.sort();

    timings[timings.len() / 2]
}

#[test]
fn a_workspace_switch_stays_inside_the_interaction_budget() {
    let Some(mut session) = started() else {
        return;
    };

    let workspaces = ["layout", "shading"];
    let timings = (0..ROUNDS)
        .map(|round| {
            let started = Instant::now();

            session.show_workspace(workspaces[round % 2], None);
            assert!(session.composed_items() > 0);
            session.note_painted();

            started.elapsed()
        })
        .collect();
    let switch = median(timings);

    println!("workspace switch median {:.3} ms", switch.as_secs_f64() * 1000.0);

    assert!(switch <= INTERACTION_BUDGET, "a workspace switch took {switch:?}, over {INTERACTION_BUDGET:?}");
}

#[test]
fn a_pointer_move_stays_inside_the_interaction_budget() {
    let Some(mut session) = started() else {
        return;
    };

    let timings = (0..ROUNDS)
        .map(|round| {
            let moved = RegionEvent::PointerMoved {
                point: RegionPoint { x: 100.0 + round as f32, y: 12.0 },
                modifiers: KeyModifiers::default(),
            };
            let started = Instant::now();

            if session.respond(&moved) {
                session.composed_items();
                session.note_painted();
            }

            started.elapsed()
        })
        .collect();
    let moved = median(timings);

    println!("pointer move median {:.3} ms", moved.as_secs_f64() * 1000.0);

    assert!(moved <= INTERACTION_BUDGET, "a pointer move took {moved:?}, over {INTERACTION_BUDGET:?}");
}

#[test]
fn the_gpu_present_is_measured_apart_from_the_interaction() {
    let Some(mut session) = started() else {
        return;
    };

    let timings = (0..ROUNDS)
        .map(|_| {
            session.forget_painting();
            session.composed_items();

            let started = Instant::now();

            session.painted().expect("the interface paints");

            started.elapsed()
        })
        .collect();
    let present = median(timings);

    println!("gpu present median {:.3} ms", present.as_secs_f64() * 1000.0);
}
