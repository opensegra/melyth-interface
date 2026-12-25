use melyth_action_values::operator_connection::OperatorId;
use melyth_app::component_shot::offscreen_surface;
use melyth_app::detached_layer::DetachedLayer;
use melyth_app::host_application::shown_workspaces;
use melyth_app::host_chrome::chrome_of;
use melyth_app::interface_session::InterfaceSession;
use melyth_application::engine_host::hosted_engine_of;
use melyth_application::engine_host::hosted_project_of;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_render::renderer_core_viewport_new::gpu::shared_context;
use melyth_render::renderer_core_viewport_new::window_surface::WindowSurface;
use melyth_screen_values::editor_area_state::workspace_layout_store::WorkspaceLayoutStore;

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 2.0;

fn opened_twin_session() -> Option<InterfaceSession> {
    let (surface, _layer) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;

    for (id, layout, uses_inspector) in shown_workspaces() {
        session.adopt_workspace(&id, layout, uses_inspector);
    }

    session.show_workspace("layout", None);
    session.set_chrome(chrome_of(&WorkspaceLayoutStore::default(), "layout", false));

    if !session.started_twin_case() {
        return None;
    }

    session.refreshed_areas();
    session.composed_items();
    session.note_painted();

    Some(session)
}

fn opened_twin_session_with_a_bound_view() -> Option<(InterfaceSession, DetachedLayer)> {
    let context = shared_context()?;
    let mut session = opened_twin_session()?;
    let (area_id, content) = session.viewport_areas().into_iter().next()?;
    let layer = DetachedLayer::sized(content.width, content.height, PIXELS_PER_POINT);
    let drawn = layer.drawn_surface(&context.instance)?;
    let pixels = |points: f32| (points * PIXELS_PER_POINT) as u32;
    let (viewport, gpu) = WindowSurface::new(drawn, pixels(content.width), pixels(content.height))?;

    assert!(session.bind_viewport(area_id, viewport, gpu), "the viewport area took no view");

    Some((session, layer))
}

fn pressed_over_viewport(session: &mut InterfaceSession, key: &str, modifiers: KeyModifiers) {
    let viewport = session.area_frames().into_iter().find(|(id, _)| *id == 1).expect("the viewport is shown").1;
    let inside = RegionPoint { x: viewport.x + viewport.width * 0.5, y: viewport.y + viewport.height * 0.5 };

    session.respond(&RegionEvent::PointerMoved { point: inside, modifiers: KeyModifiers::default() });
    session.respond(&RegionEvent::KeyPressed { key: key.to_owned(), modifiers });
}

#[test]
fn a_over_the_viewport_in_object_mode_selects_every_object() {
    let Some(mut session) = opened_twin_session() else {
        return;
    };

    pressed_over_viewport(&mut session, "a", KeyModifiers::default());

    let project = hosted_project_of(session.melyth().engine.as_ref()).expect("the host holds an engine");
    let (selected, objects) = (project.selection().selected.len(), project.parts().len());

    assert_eq!(selected, objects, "A over the viewport left {selected} of {objects} objects selected");
}

#[test]
fn h_over_the_viewport_in_object_mode_runs_hide() {
    let Some(mut session) = opened_twin_session() else {
        return;
    };

    pressed_over_viewport(&mut session, "h", KeyModifiers::default());

    assert_eq!(session.melyth().engine.history_facts().operators_run, 1, "H over the viewport ran no operator");
}

#[test]
fn a_numpad_digit_over_the_viewport_turns_the_view_and_ctrl_numpad_is_not_a_subdivision_level() {
    let Some(mut session) = opened_twin_session() else {
        return;
    };

    let numpad = KeyModifiers { numeric_pad: true, ..KeyModifiers::default() };
    let ctrl_numpad = KeyModifiers { control: true, numeric_pad: true, ..KeyModifiers::default() };

    pressed_over_viewport(&mut session, "1", numpad);

    let front = session.twin_digest()["key_route"]["operation"].as_str().map(str::to_owned);

    pressed_over_viewport(&mut session, "1", ctrl_numpad);

    let back = session.twin_digest()["key_route"]["operation"].as_str().map(str::to_owned);

    assert!(
        front.as_deref().is_some_and(|operation| operation.starts_with(OperatorId::VIEW3D_VIEW_AXIS.idname())),
        "{front:?}"
    );
    assert!(
        back.as_deref().is_some_and(|operation| operation.starts_with(OperatorId::VIEW3D_VIEW_AXIS.idname())),
        "{back:?}"
    );
}

#[test]
fn an_orthographic_axis_view_reports_a_view_matrix_centred_on_the_pivot() {
    let Some((mut session, _layer)) = opened_twin_session_with_a_bound_view() else {
        return;
    };

    let numpad = KeyModifiers { numeric_pad: true, ..KeyModifiers::default() };

    pressed_over_viewport(&mut session, "1", numpad);

    let mut previous = session.twin_digest()["view"]["matrix"].clone();
    let settled = (0..400).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(5));
        session.advance(0.0);

        let current = session.twin_digest()["view"]["matrix"].clone();
        let unchanged = current == previous;

        previous = current;

        unchanged
    });

    assert!(settled, "the view never settled on the front axis");

    let view = &session.twin_digest()["view"];
    let depth_offset = view["matrix"][2][3].as_f64().unwrap_or(f64::NAN);
    let reference_depth_offset = -0.046;

    assert_eq!(view["perspective"].as_str(), Some("ORTHO"), "{view}");
    assert!((depth_offset - reference_depth_offset).abs() < 1e-3, "{view}");
}

#[test]
fn local_view_and_clear_render_region_register_their_operators_as_the_reference_does() {
    let Some((mut session, _layer)) = opened_twin_session_with_a_bound_view() else {
        return;
    };

    let numpad = KeyModifiers { numeric_pad: true, ..KeyModifiers::default() };

    pressed_over_viewport(&mut session, "/", numpad);

    let local = session.twin_digest();

    assert_eq!(local["last_operator"].as_str(), Some("VIEW3D_OT_localview"), "{}", local["key_route"]);
    assert_eq!(local["operators_run"].as_u64(), Some(1));
    assert_eq!(local["dirty"].as_bool(), Some(true), "VIEW3D_OT_localview pushes an undo step");

    let ctrl_alt = KeyModifiers { control: true, option: true, ..KeyModifiers::default() };

    pressed_over_viewport(&mut session, "b", ctrl_alt);

    let cleared = session.twin_digest();

    assert_eq!(cleared["last_operator"].as_str(), Some("VIEW3D_OT_clear_render_border"), "{}", cleared["key_route"]);
    assert_eq!(cleared["operators_run"].as_u64(), Some(2));
}

#[test]
fn deleting_the_active_object_shows_the_scene_tab_as_the_reference_falls_back() {
    let Some(mut session) = opened_twin_session() else {
        return;
    };

    pressed_over_viewport(&mut session, "forward_delete", KeyModifiers::default());

    let digest = session.twin_digest();

    assert_eq!(digest["last_operator"].as_str(), Some("OBJECT_OT_delete"), "{}", digest["key_route"]);
    assert_eq!(digest["properties_tab"].as_str(), Some("SCENE"), "buttons_context.cc:840-846");
}

#[test]
fn last_operator_falls_back_to_action_and_operator_history() {
    let Some(mut session) = opened_twin_session() else {
        return;
    };

    pressed_over_viewport(&mut session, "h", KeyModifiers::default());

    let digest = session.twin_digest();
    let expected = digest["last_operator"].as_str().map(str::to_owned);

    assert_eq!(digest["operators_run"].as_u64(), Some(1));
    assert!(expected.is_some(), "expected H to record a last_operator");

    let engine =
        hosted_engine_of(session.melyth().engine.as_mut()).unwrap_or_else(|| panic!("the app hosts no engine"));

    if let Some(last) = &mut engine.history.last_operation {
        last.performed = None;
    }

    assert_eq!(session.twin_digest()["last_operator"].as_str().map(str::to_owned), expected);

    let engine =
        hosted_engine_of(session.melyth().engine.as_mut()).unwrap_or_else(|| panic!("the app hosts no engine"));

    engine.history.last_operation = None;

    assert_eq!(session.twin_digest()["last_operator"].as_str().map(str::to_owned), expected);
}

#[test]
fn a_twice_over_the_viewport_registers_one_select_all_as_the_second_changes_nothing() {
    let Some(mut session) = opened_twin_session() else {
        return;
    };

    pressed_over_viewport(&mut session, "a", KeyModifiers::default());
    pressed_over_viewport(&mut session, "a", KeyModifiers::default());

    let digest = session.twin_digest();

    assert_eq!(digest["last_operator"].as_str(), Some("OBJECT_OT_select_all"), "{}", digest["key_route"]);
    assert_eq!(digest["operators_run"].as_u64(), Some(1), "object_select_all_exec cancels when nothing changes");
}

#[test]
fn shift_d_over_the_viewport_duplicates_and_registers_nothing_while_its_move_runs() {
    let Some((mut session, _layer)) = opened_twin_session_with_a_bound_view() else {
        return;
    };

    let objects = hosted_project_of(session.melyth().engine.as_ref()).expect("the host holds an engine").parts().len();

    pressed_over_viewport(&mut session, "d", KeyModifiers { shift: true, ..KeyModifiers::default() });

    let digest = session.twin_digest();

    assert_eq!(
        hosted_project_of(session.melyth().engine.as_ref()).expect("the host holds an engine").parts().len(),
        objects + 1,
        "{}",
        digest["key_route"]
    );
    assert_eq!(
        digest["operators_run"].as_u64(),
        Some(0),
        "the macro registers when its modal translate ends (wm_operator_type.cc:392-401)"
    );
}

#[test]
fn numpad_0_looks_through_the_camera_and_keeps_the_free_view_s_distance() {
    let Some((mut session, _layer)) = opened_twin_session_with_a_bound_view() else {
        return;
    };

    let free_distance = session.twin_digest()["view"]["distance"].as_f64();

    pressed_over_viewport(&mut session, "0", KeyModifiers { numeric_pad: true, ..KeyModifiers::default() });

    let through = (0..400).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(5));
        session.advance(0.0);

        session.twin_digest()["view"]["perspective"].as_str() == Some("CAMERA")
    });
    let view = &session.twin_digest()["view"];

    assert!(through, "the view never went through the camera: {view}");

    assert_eq!(view["perspective"].as_str(), Some("CAMERA"), "{view}");
    assert_eq!(view["distance"].as_f64(), free_distance, "rv3d->dist stays the free view's through the camera");
}

#[test]
fn c_over_the_viewport_waits_for_the_circle_and_registers_nothing() {
    let Some(mut session) = opened_twin_session() else {
        return;
    };

    let selected = hosted_project_of(session.melyth().engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .selected
        .len();

    pressed_over_viewport(&mut session, "c", KeyModifiers::default());

    let digest = session.twin_digest();

    assert_eq!(digest["operators_run"].as_u64(), Some(0), "{}", digest["key_route"]);
    assert_eq!(
        hosted_project_of(session.melyth().engine.as_ref())
            .expect("the host holds an engine")
            .selection()
            .selected
            .len(),
        selected
    );
}

fn right_clicked_viewport(session: &mut InterfaceSession) {
    let viewport = session.area_frames().into_iter().find(|(id, _)| *id == 1).expect("the viewport is shown").1;
    let point = RegionPoint { x: viewport.x + viewport.width * 0.5, y: viewport.y + viewport.height * 0.5 };
    let modifiers = KeyModifiers::default();

    session.respond(&RegionEvent::PointerMoved { point, modifiers });
    session.respond(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Secondary,
        modifiers,
        clicks: 1,
    });
}

#[test]
fn a_right_click_in_object_mode_opens_the_object_context_menu() {
    let Some(mut session) = opened_twin_session() else {
        return;
    };

    right_clicked_viewport(&mut session);

    assert!(session.popup_kinds().iter().any(|kind| kind.contains("menu")), "{:?}", session.popup_kinds());
}

#[test]
fn a_right_click_in_sculpt_mode_opens_the_brush_panel() {
    let Some(mut session) = opened_twin_session() else {
        return;
    };

    assert!(session.run_operator(&PressedOperation::of_operator(OperatorId::SCULPT_SCULPTMODE_TOGGLE)));
    session.refreshed_areas();
    right_clicked_viewport(&mut session);

    assert!(session.popup_kinds().iter().any(|kind| kind.contains("hosted")), "{:?}", session.popup_kinds());
}
