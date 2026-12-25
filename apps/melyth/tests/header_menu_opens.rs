use melyth_action_values::operator_connection::OperatorId;
use melyth_app::component_shot::offscreen_surface;
use melyth_app::host_application::shown_workspaces;
use melyth_app::interface_session::InterfaceSession;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 2.0;

fn opened_session_of(workspace: &str) -> Option<InterfaceSession> {
    let (surface, _layer) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT)
        .expect("the interface font reads");

    for (id, layout, uses_inspector) in shown_workspaces() {
        session.adopt_workspace(&id, layout, uses_inspector);
    }

    session.show_workspace(workspace, None);
    session.refreshed_areas();
    session.composed_items();
    session.note_painted();

    Some(session)
}

fn middle_of(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + rect.width * 0.5, y: rect.y + rect.height * 0.5 }
}

fn clicked(session: &mut InterfaceSession, point: RegionPoint) {
    session.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });
    session.respond(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });
    session.respond(&RegionEvent::PointerReleased {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    });
}

fn opened_session() -> Option<InterfaceSession> {
    opened_session_of("layout")
}

#[test]
fn clicking_a_header_menu_opens_it_over_the_screen() {
    let Some(mut session) = opened_session() else {
        return;
    };

    let menus: Vec<(String, PointRect)> =
        session.control_places().into_iter().filter(|(control_id, _)| control_id.contains("_MT_")).collect();

    println!("{} menu controls", menus.len());
    for (control_id, rect) in menus.iter().take(12) {
        println!("  {control_id} at {rect:?}");
    }

    let (control_id, rect) = menus.first().cloned().expect("the layout workspace draws at least one header menu");

    clicked(&mut session, middle_of(rect));

    assert!(session.popups_open(), "clicking {control_id} opened no popup");
}

#[test]
fn every_header_menu_the_layout_workspace_draws_opens_when_it_is_clicked() {
    let Some(mut session) = opened_session() else {
        return;
    };

    let menus: Vec<(String, PointRect)> =
        session.control_places().into_iter().filter(|(control_id, _)| control_id.contains("_MT_")).collect();

    assert!(menus.len() >= 4, "{} menu controls", menus.len());

    for (control_id, rect) in menus {
        clicked(&mut session, middle_of(rect));

        let opened = session.popups_open();

        session.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: KeyModifiers::default() });

        assert!(opened, "clicking {control_id} opened no popup");
        assert!(!session.popups_open(), "{control_id} stayed open after Escape");
    }
}

#[test]
fn every_workspace_opens_every_header_menu_it_draws() {
    let workspaces: Vec<String> = shown_workspaces().into_iter().map(|(id, _, _)| id).collect();

    assert!(workspaces.len() > 4, "{workspaces:?}");

    let mut unopened: Vec<String> = Vec::new();

    for workspace in workspaces {
        let Some(mut session) = opened_session_of(&workspace) else {
            return;
        };

        let menus: Vec<(String, PointRect)> =
            session.control_places().into_iter().filter(|(control_id, _)| control_id.contains("_MT_")).collect();

        for (control_id, rect) in menus {
            clicked(&mut session, middle_of(rect));

            if !session.popups_open() {
                unopened.push(format!("{workspace}: {control_id}"));
            }

            session.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: KeyModifiers::default() });
        }
    }

    assert!(unopened.is_empty(), "{} menus opened nothing: {unopened:#?}", unopened.len());
}

#[test]
fn an_operator_named_by_a_menu_row_reaches_an_area_of_the_screen() {
    let Some(mut session) = opened_session() else {
        return;
    };

    assert!(
        session.run_operator(&PressedOperation::of_operator(OperatorId::VIEW3D_VIEW_CAMERA)),
        "no area took view3d.view_camera"
    );
    assert!(
        session.run_operator(&PressedOperation::of_operator(OperatorId::OBJECT_SELECT_ALL)),
        "no area took object.select_all"
    );
}
