use melyth_action_values::actions::modeling_curve_point_selection::HandleDisplay;
use melyth_action_values::operator_connection::operator_place::{
    PointerAxisView, PointerHandleDisplay, PointerViewWindow, ViewFacts,
};
use melyth_actions::render_gpu_core::axis_view::AxisView;
use melyth_interface_orchestrator::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

pub fn view_facts_of(view: &mut View, session: &mut dyn ViewEngineSession) -> ViewFacts {
    view.sync(session);

    let camera = view.camera;
    let size = view.size_pixels();
    let types = view.object_types();

    ViewFacts {
        target: camera.target.to_array(),
        rotation: camera.rotation.to_array(),
        distance: camera.distance,
        lens_mm: camera.lens_mm,
        orthographic: camera.orthographic,
        axis_view: camera.axis_view.map(pointer_axis_of),
        clip_start: camera.clip_start,
        clip_end: camera.clip_end,
        window: camera.window.map(|window| PointerViewWindow {
            centre: window.centre.to_array(),
            half_extent: window.half_extent.to_array(),
            depth_shear: window.depth_shear.to_array(),
        }),
        width_pixels: size.x,
        height_pixels: size.y,
        pixels_per_point: view.pixels_per_point,
        xray: view.shading.xray_active(),
        curve_handles: pointer_handles_of(view.scene_options.overlays.curve_handles),
        shows_extras: view.scene_options.overlays.shows_extras(),
        local_parts: view.local_parts().map(|parts| parts.iter().map(|part| part.0).collect()),
        hidden_collections: view
            .local_collections()
            .map(|collections| collections.iter().map(|collection| collection.0).collect()),
        hidden_object_kinds: types.hidden,
        unselectable_object_kinds: types.unselectable,
        looked_through_camera: view.looked_through_camera(session).map(|part| part.0),
        through_camera: view.is_through_camera(),
        locked: view.lock.object.is_some() || view.lock.cursor,
    }
}

const fn pointer_axis_of(axis: AxisView) -> PointerAxisView {
    match axis {
        AxisView::Right => PointerAxisView::Right,
        AxisView::Left => PointerAxisView::Left,
        AxisView::Back => PointerAxisView::Back,
        AxisView::Front => PointerAxisView::Front,
        AxisView::Top => PointerAxisView::Top,
        AxisView::Bottom => PointerAxisView::Bottom,
    }
}

const fn pointer_handles_of(handles: HandleDisplay) -> PointerHandleDisplay {
    match handles {
        HandleDisplay::None => PointerHandleDisplay::None,
        HandleDisplay::Selected => PointerHandleDisplay::Selected,
        HandleDisplay::All => PointerHandleDisplay::All,
    }
}
