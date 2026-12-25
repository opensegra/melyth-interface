use melyth_app::component_shot::offscreen_surface;
use melyth_app::detached_layer::DetachedLayer;
use melyth_app::host_viewport::{ViewportScroll, area_under, pixel_in_area};
use melyth_app::interface_session::InterfaceSession;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};
use melyth_render::renderer_core_viewport_new::gpu::shared_context;
use melyth_render::renderer_core_viewport_new::window_surface::WindowSurface;
use melyth_screen_values::navigation_drag::NavigationDrag;

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 2.0;

fn viewport_only() -> ScreenAreaTree {
    ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }
}

pub fn session_with_a_bound_viewport_in(layout: ScreenAreaTree) -> Option<(InterfaceSession, DetachedLayer, i64)> {
    let context = shared_context()?;
    let (surface, _interface) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;

    session.show_workspace("layout", Some(layout));
    session.refreshed_areas();
    session.composed_items();

    let (area_id, content) = session.viewport_areas().into_iter().next()?;
    let layer = DetachedLayer::sized(content.width, content.height, PIXELS_PER_POINT);
    let drawn = layer.drawn_surface(&context.instance)?;
    let pixels = |points: f32| (points * PIXELS_PER_POINT) as u32;
    let (viewport, gpu) = WindowSurface::new(drawn, pixels(content.width), pixels(content.height))?;

    assert!(session.bind_viewport(area_id, viewport, gpu), "the viewport area took no view");

    Some((session, layer, area_id))
}

#[test]
fn a_two_finger_scroll_over_the_viewport_orbits_its_camera() {
    let Some((mut session, _layer, area_id)) = session_with_a_bound_viewport_in(viewport_only()) else {
        return;
    };

    let before = session.viewport_camera(area_id).expect("the bound view has a camera");
    let content = session.viewport_areas().into_iter().find(|(id, _)| *id == area_id).expect("the area is shown").1;
    let middle = content.centre();

    session.scroll_viewport(
        area_id,
        ViewportScroll::Orbit { by_x: 24.0, by_y: 8.0 },
        pixel_in_area(middle, content, PIXELS_PER_POINT),
        (content.width, content.height),
    );

    let after = session.viewport_camera(area_id).expect("the bound view still has a camera");

    assert_ne!(before.0, after.0, "the camera did not turn");
    assert_eq!(before.1, after.1, "orbiting changed the distance");
}

#[test]
fn a_pinch_scroll_over_the_viewport_zooms_its_camera() {
    let Some((mut session, _layer, area_id)) = session_with_a_bound_viewport_in(viewport_only()) else {
        return;
    };

    let before = session.viewport_camera(area_id).expect("the bound view has a camera");
    let content = session.viewport_areas().into_iter().find(|(id, _)| *id == area_id).expect("the area is shown").1;
    let middle = content.centre();

    session.scroll_viewport(
        area_id,
        ViewportScroll::Zoom { factor: 0.8 },
        pixel_in_area(middle, content, PIXELS_PER_POINT),
        (content.width, content.height),
    );

    let after = session.viewport_camera(area_id).expect("the bound view still has a camera");

    assert_ne!(before.1, after.1, "the camera did not move in or out");
}

#[test]
fn a_held_drag_over_the_viewport_orbits_its_camera() {
    let Some((mut session, _layer, area_id)) = session_with_a_bound_viewport_in(viewport_only()) else {
        return;
    };

    let before = session.viewport_camera(area_id).expect("the bound view has a camera");
    let content = session.viewport_areas().into_iter().find(|(id, _)| *id == area_id).expect("the area is shown").1;
    let from = content.centre();
    let to = RegionPoint { x: from.x + 40.0, y: from.y + 10.0 };

    session.begin_navigation(area_id, NavigationDrag::Orbit, pixel_in_area(from, content, PIXELS_PER_POINT));
    session.drag_navigation(
        area_id,
        NavigationDrag::Orbit,
        pixel_in_area(to, content, PIXELS_PER_POINT),
        (to.x - from.x, to.y - from.y),
        (content.width, content.height),
    );
    session.end_navigation(area_id);

    let after = session.viewport_camera(area_id).expect("the bound view still has a camera");

    assert_ne!(before.0, after.0, "the camera did not turn");
}

#[test]
fn a_point_outside_every_viewport_names_no_area_to_navigate() {
    let Some((session, _layer, area_id)) = session_with_a_bound_viewport_in(viewport_only()) else {
        return;
    };

    let areas = session.viewport_areas();
    let content = areas.iter().find(|(id, _)| *id == area_id).expect("the area is shown").1;
    let inside = RegionPoint { x: content.x + 4.0, y: content.y + 4.0 };
    let outside = RegionPoint { x: content.x + content.width + 40.0, y: content.y + content.height + 40.0 };

    assert_eq!(area_under(inside, &areas).map(|(id, _)| id), Some(area_id));
    assert_eq!(area_under(outside, &areas).map(|(id, _)| id), None);
}
