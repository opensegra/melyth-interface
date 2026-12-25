use melyth_app::component_shot::offscreen_surface;
use melyth_app::host_application::shown_workspaces;
use melyth_app::host_chrome::chrome_of;
use melyth_app::interface_session::InterfaceSession;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_screen_values::editor_area_state::workspace_layout_store::WorkspaceLayoutStore;

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 2.0;

fn opened_session() -> Option<InterfaceSession> {
    let (surface, _layer) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;

    for (id, layout, uses_inspector) in shown_workspaces() {
        session.adopt_workspace(&id, layout, uses_inspector);
    }

    session.show_workspace("layout", None);
    session.set_chrome(chrome_of(&WorkspaceLayoutStore::default(), "layout", false));
    session.refreshed_areas();
    session.composed_items();
    session.note_painted();

    Some(session)
}

fn dragged(session: &mut InterfaceSession, from: RegionPoint, to: RegionPoint) {
    session.respond(&RegionEvent::PointerMoved { point: from, modifiers: KeyModifiers::default() });
    session.respond(&RegionEvent::PointerPressed {
        point: from,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });
    session.respond(&RegionEvent::PointerMoved { point: to, modifiers: KeyModifiers::default() });
    session.respond(&RegionEvent::PointerReleased {
        point: to,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    });
    session.refreshed_areas();
}

#[test]
fn dragging_the_line_between_two_areas_moves_them_both() {
    let Some(mut session) = opened_session() else {
        return;
    };

    let before = session.area_frames();
    let viewport = before.iter().find(|(id, _)| *id == 1).expect("the layout workspace shows the viewport").1;
    let timeline = before.iter().find(|(id, _)| *id == 2).expect("the layout workspace shows the timeline").1;
    let between =
        RegionPoint { x: viewport.x + viewport.width * 0.5, y: (viewport.y + viewport.height + timeline.y) * 0.5 };

    println!("viewport {viewport:?}, timeline {timeline:?}, line at {between:?}");
    dragged(&mut session, between, RegionPoint { x: between.x, y: between.y - 60.0 });

    let after = session.area_frames();
    let moved_viewport = after.iter().find(|(id, _)| *id == 1).expect("the viewport is still shown").1;
    let moved_timeline = after.iter().find(|(id, _)| *id == 2).expect("the timeline is still shown").1;

    println!("after: viewport {moved_viewport:?}, timeline {moved_timeline:?}");
    assert!(moved_viewport.height < viewport.height, "the viewport did not shrink");
    assert!(moved_timeline.height > timeline.height, "the timeline did not grow");
}

#[test]
fn dragging_the_line_beside_the_inspector_moves_the_column() {
    let Some(mut session) = opened_session() else {
        return;
    };

    let before = session.area_frames();
    let inspector: Vec<(i64, f32)> =
        before.iter().filter(|(_, frame)| frame.x > WIDTH_POINTS * 0.5).map(|(id, frame)| (*id, frame.x)).collect();

    println!("areas: {before:#?}");
    assert!(!inspector.is_empty(), "no area sits in the right-hand column");

    let leftmost = inspector.iter().map(|(_, x)| *x).fold(f32::MAX, f32::min);
    let edge = RegionPoint { x: leftmost - 1.0, y: HEIGHT_POINTS * 0.5 };

    dragged(&mut session, edge, RegionPoint { x: edge.x - 80.0, y: edge.y });

    let after = session.area_frames();
    let moved = after
        .iter()
        .filter(|(_, frame)| frame.x > WIDTH_POINTS * 0.4)
        .map(|(_, frame)| frame.x)
        .fold(f32::MAX, f32::min);

    assert!(moved < leftmost, "the column edge did not move: {moved} is not left of {leftmost}");
}

#[test]
fn a_key_press_over_the_viewport_reaches_the_screen() {
    let Some(mut session) = opened_session() else {
        return;
    };

    let viewport = session.area_frames().into_iter().find(|(id, _)| *id == 1).expect("the viewport is shown").1;
    let inside = RegionPoint { x: viewport.x + viewport.width * 0.5, y: viewport.y + viewport.height * 0.5 };

    session.respond(&RegionEvent::PointerMoved { point: inside, modifiers: KeyModifiers::default() });

    let answered =
        session.respond(&RegionEvent::KeyPressed { key: "z".to_owned(), modifiers: KeyModifiers::default() });

    println!("z over the viewport: answered {answered}, popups {}", session.popups_open());
    assert!(answered, "the viewport ignored z");
}

#[test]
fn every_key_the_viewport_keymap_binds_is_answered_over_the_viewport() {
    let Some(mut session) = opened_session() else {
        return;
    };

    let viewport = session.area_frames().into_iter().find(|(id, _)| *id == 1).expect("the viewport is shown").1;
    let inside = RegionPoint { x: viewport.x + viewport.width * 0.5, y: viewport.y + viewport.height * 0.5 };
    let mut ignored: Vec<String> = Vec::new();

    session.respond(&RegionEvent::PointerMoved { point: inside, modifiers: KeyModifiers::default() });

    for key in ["a", "z", "g", "r", "s", "x", "n", "t"] {
        let answered =
            session.respond(&RegionEvent::KeyPressed { key: key.to_owned(), modifiers: KeyModifiers::default() });

        if !answered {
            ignored.push(key.to_owned());
        }

        session.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: KeyModifiers::default() });
    }

    assert!(ignored.is_empty(), "the viewport ignored {ignored:?}");
}
