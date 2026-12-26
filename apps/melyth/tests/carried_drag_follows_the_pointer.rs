use melyth_app::component_shot::offscreen_surface;
use melyth_app::interface_session::InterfaceSession;
use melyth_interface::hit_path::drag_payload::DragPayload;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 2.0;
const CARRIED: &str = "node_group:Array";

fn properties_only() -> ScreenAreaTree {
    ScreenAreaTree::Area { id: 4, editor: ScreenEditor::Properties { tab: "object".to_owned() } }
}

fn opened_session() -> Option<InterfaceSession> {
    let (surface, _layer) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;

    session.show_workspace("layout", Some(properties_only()));
    session.refreshed_areas();
    session.composed_items();
    session.note_painted();

    Some(session)
}

fn centre_of(session: &InterfaceSession, control_id: &str) -> Option<RegionPoint> {
    let (_, rect) = session.control_places().into_iter().find(|(found, _)| found == control_id)?;

    Some(RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height })
}

fn moved(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() }
}

fn released(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers: KeyModifiers::default() }
}

#[test]
fn a_carried_drag_accents_the_field_under_the_pointer_and_lets_go_on_release() {
    let Some(mut session) = opened_session() else {
        return;
    };

    let places = session.control_places();
    let Some((field, rect)) = places.iter().find(|(id, _)| id.ends_with("objects[\"Cube\"].name")).cloned() else {
        panic!("the object tab draws no name field, so nothing can be dropped on it: {} places", places.len());
    };

    let over = RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height };
    let away = RegionPoint { x: WIDTH_POINTS - 1.0, y: HEIGHT_POINTS - 1.0 };

    assert_eq!(session.carried_drag_over(), None, "nothing is carried before a drag starts");

    session.carry_drag(DragPayload::Named(CARRIED.to_owned()), PointRect::new(0.0, 0.0, 40.0, 40.0));
    session.respond(&moved(over));

    assert_eq!(session.carried_drag_over(), Some(rect), "the field under the pointer is the accented target: {field}");

    session.respond(&moved(away));

    assert_eq!(session.carried_drag_over(), None, "off every target the accent goes away");

    session.respond(&moved(over));
    session.respond(&released(over));

    assert_eq!(session.carried_drag_over(), None, "a release lets the drag go");
}

#[test]
fn a_pointer_move_with_nothing_carried_accents_nothing() {
    let Some(mut session) = opened_session() else {
        return;
    };
    let Some(point) = centre_of(&session, "properties.tab.object")
        .or_else(|| session.control_places().first().map(|(_, rect)| RegionPoint { x: rect.x + 1.0, y: rect.y + 1.0 }))
    else {
        return;
    };

    session.respond(&moved(point));

    assert_eq!(session.carried_drag_over(), None);
}
