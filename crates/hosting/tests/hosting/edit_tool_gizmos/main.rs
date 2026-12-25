use std::num::NonZeroU32;

use glam::{Quat, Vec2, Vec3};
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::preferences::defaults::degenerate_threshold_metres;
use melyth_actions::mesh::MeshAction;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::pipeline::pipeline_actions::PipelineAction;
use melyth_actions::render_gpu_core::{OrbitCamera, turntable};
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_session::ApplicationSession;
use melyth_engine_session::stroke_session::StrokeSession;
use melyth_engine_session::tool_gizmo_values::{EditToolGizmoKind, EditToolGizmos, ToolGizmoHandle};
use melyth_engine_session::transform_session::{
    TransformPress, TransformSession, TransformStart, TransformTrack, TransformViewInputs,
};
use melyth_engine_session::view_gizmo_part::ViewGizmoPart;
use melyth_engine_session::view_gizmo_settings::ViewGizmos;
use melyth_engine_session::view_projection::ViewProjection;
use melyth_engine_session::view_session_ids::ViewId;
use melyth_operators::edit_tool_gizmos::tool_gizmo_strokes::{EditToolGizmosEngineInternals, projected, unit};
use melyth_operators::engine_view_tools::tool_gizmo_shape::ToolGizmoShape;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_render::view_draw_session::ViewDrawSession;

const VIEW: ViewId = ViewId(NonZeroU32::MIN);
const UNIT_PIXELS: f32 = 75.0;

fn applied(engine: &mut Engine, action: Action) {
    let finished = ApplicationSession::for_user(engine).apply_stroke_action(action);

    assert!(finished, "the action finishes");
}

fn view() -> ViewProjection {
    ViewProjection {
        camera: OrbitCamera { distance: 15.0, rotation: turntable(0.6, 0.35), ..OrbitCamera::default() },
        width_pixels: 800.0,
        height_pixels: 600.0,
    }
}

fn editing_cube() -> Engine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let cube = engine
        .document
        .project
        .parts()
        .iter()
        .find(|part| part.name == "Cube")
        .map(|part| part.id.0)
        .unwrap_or_default();

    applied(
        &mut engine,
        Action::Pipeline(PipelineAction::Execute {
            command: Box::new(Command::SetSelection { selected: vec![PartId(cube)], active: Some(PartId(cube)) }),
            gesture: Default::default(),
        }),
    );
    applied(&mut engine, Action::Object(ObjectAction::ToggleEditMode));

    engine
}

fn shape_of(engine: &mut Engine, gizmos: &EditToolGizmos, handle: ToolGizmoHandle) -> ToolGizmoShape {
    engine
        .placed_tool_handles(gizmos, &view(), UNIT_PIXELS)
        .into_iter()
        .find(|placed| {
            let pressed_shape = !matches!(handle, ToolGizmoHandle::SpinStart { .. })
                || matches!(placed.shape, ToolGizmoShape::Button { .. });

            placed.handle == handle && pressed_shape
        })
        .map(|placed| placed.shape)
        .unwrap_or_else(|| panic!("no {handle:?} handle"))
}

fn pixel_of(shape: &ToolGizmoShape) -> Vec2 {
    let point = match *shape {
        ToolGizmoShape::Button { at, .. } => at,
        ToolGizmoShape::Arrow { from, along, length, .. } => from + along * length * 0.5,
        ToolGizmoShape::Bar { centre, .. }
        | ToolGizmoShape::Ring { centre, .. }
        | ToolGizmoShape::Cross { centre, .. } => centre,
        ToolGizmoShape::Cone { tip, .. } => tip,
        ToolGizmoShape::Disc(disc) => disc.at,
        ToolGizmoShape::Dial(dial) => dial.centre + dial.up * dial.radius,
    };

    view().screen_point_of(point).unwrap_or_default()
}

fn pressed(gizmos: EditToolGizmos, handle: ToolGizmoHandle, pixel: Vec2) -> TransformPress {
    TransformPress {
        start: TransformStart::ToolGizmo { gizmos, handle },
        pixel,
        gesture: 1,
        inputs: TransformViewInputs {
            projection: view(),
            grid_metres: 1.0,
            sees_through: false,
            curve_handles_hidden: false,
            gizmos: ViewGizmos::default(),
        },
    }
}

fn moved_to(pixel: Vec2) -> TransformTrack {
    TransformTrack { pixel: Some(pixel), snaps: false, precise: false }
}

fn last_spin_degrees(engine: &Engine) -> f32 {
    let Some(Action::Mesh(MeshAction::SpinElements { angle_degrees, .. })) =
        engine.last_operation().and_then(|last| last.performed.as_ref())
    else {
        return f32::NAN;
    };

    *angle_degrees
}

fn last_bisect_plane_co(engine: &Engine) -> Vec3 {
    let Some(Action::Mesh(MeshAction::BisectElements { plane_co, .. })) =
        engine.last_operation().and_then(|last| last.performed.as_ref())
    else {
        return Vec3::ZERO;
    };

    plane_co.map_or(Vec3::ZERO, Vec3::from)
}

fn geometry_of(engine: &Engine) -> Vec<[f32; 3]> {
    let mut points: Vec<[f32; 3]> = engine
        .document
        .project
        .meshes()
        .iter()
        .filter_map(|mesh| mesh.imported.as_ref())
        .flat_map(|imported| imported.geometry().polygons.positions().iter().map(|point| point.to_array()))
        .collect();

    points.sort_by(|first, second| first.partial_cmp(second).unwrap_or(std::cmp::Ordering::Equal));

    points
}

#[test]
fn a_tool_gizmo_press_runs_the_active_tool() {
    assert!(
        ViewGizmoPart::Tool(ToolGizmoHandle::Generic).runs_the_active_tool(),
        "pressing it runs the tool, as the gizmo carries the tool's keymap"
    );
}

#[test]
fn the_tool_gizmo_strokes_are_drawn_through_the_session() {
    let mut engine = editing_cube();
    let gizmos = EditToolGizmos { tool: EditToolGizmoKind::Extrude, extrude_xyz: true, ..EditToolGizmos::default() };
    let mut session = ApplicationSession::for_user(&mut engine);
    let (lines, fills) = session.edit_tool_gizmo_strokes(&gizmos, &view(), UNIT_PIXELS, None);

    assert!(!lines.is_empty() && !fills.is_empty(), "helplines, discs and plus marks are drawn");

    let shape = shape_of(&mut session.engine, &gizmos, ToolGizmoHandle::Extrude(1));

    assert_eq!(
        session.edit_tool_gizmo_at(&gizmos, &view(), UNIT_PIXELS, (pixel_of(&shape), 4.0)),
        Some(ToolGizmoHandle::Extrude(1))
    );
}

#[test]
fn a_spin_button_dragged_through_the_session_sets_the_angle_in_one_undo_step() {
    let mut engine = editing_cube();
    let gizmos = EditToolGizmos { tool: EditToolGizmoKind::Spin, ..EditToolGizmos::default() };
    let start = ToolGizmoHandle::SpinStart { axis: 2, positive: true };
    let pixel = pixel_of(&shape_of(&mut engine, &gizmos, start));
    let before = geometry_of(&engine);
    let mut session = ApplicationSession::for_user(&mut engine);
    let began =
        session.begin_view_transform(VIEW, pressed(gizmos, start, pixel)).unwrap_or_else(|error| panic!("{error}"));

    assert!(began, "pressing the button starts the spin");
    assert_eq!(last_spin_degrees(&session.engine), 90.0, "a press spins a quarter turn");

    let spin = session.engine.last_spin().unwrap_or_else(|| panic!("no spin"));
    let turned = Quat::from_axis_angle(spin.axis, 30f32.to_radians());
    let pressed_point = view().on_plane(pixel, spin.centre, spin.axis).unwrap_or_default();
    let target = view().screen_point_of(spin.centre + turned * (pressed_point - spin.centre)).unwrap_or_default();

    assert!(session.track_view_transform(VIEW, &view(), moved_to(target)));
    assert!(
        (last_spin_degrees(&session.engine) - 60.0).abs() < 0.5,
        "a turn of the pointer the way the spin goes against lowers the angle: {}",
        last_spin_degrees(&session.engine)
    );
    assert!(session.end_view_transform(VIEW, &view(), true));
    assert!((last_spin_degrees(&session.engine) - 60.0).abs() < 0.5, "a drag keeps its angle");
    assert!(session.transform_running(VIEW).is_none(), "the engine releases the view's drag");
    assert!(
        session
            .engine
            .placed_tool_handles(&gizmos, &view(), UNIT_PIXELS)
            .iter()
            .any(|placed| placed.handle == ToolGizmoHandle::SpinAngle),
        "the redo gizmo follows the spin"
    );

    session.engine.undo().unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(geometry_of(&session.engine), before, "one undo step takes the whole spin back");
}

#[test]
fn a_spin_button_clicked_through_the_session_turns_a_full_circle() {
    let mut engine = editing_cube();
    let gizmos = EditToolGizmos { tool: EditToolGizmoKind::Spin, ..EditToolGizmos::default() };
    let start = ToolGizmoHandle::SpinStart { axis: 2, positive: true };
    let pixel = pixel_of(&shape_of(&mut engine, &gizmos, start));
    let mut session = ApplicationSession::for_user(&mut engine);
    let began =
        session.begin_view_transform(VIEW, pressed(gizmos, start, pixel)).unwrap_or_else(|error| panic!("{error}"));

    assert!(began);
    assert!(session.end_view_transform(VIEW, &view(), true));
    assert_eq!(last_spin_degrees(&session.engine), 360.0, "a click is a full turn");
}

#[test]
fn the_bisect_arrow_dragged_through_the_session_moves_the_plane_in_the_bisect_undo_step() {
    let mut engine = editing_cube();
    let gizmos = EditToolGizmos::default();
    let before = geometry_of(&engine);

    applied(
        &mut engine,
        Action::Mesh(MeshAction::BisectElements {
            plane_co: Some([0.0, 0.0, 0.0]),
            plane_no: Some([0.0, 1.0, 0.0]),
            use_fill: Default::default(),
            clear_inner: Default::default(),
            clear_outer: Default::default(),
            threshold: degenerate_threshold_metres(),
        }),
    );

    let pixel = pixel_of(&shape_of(&mut engine, &gizmos, ToolGizmoHandle::BisectDepth));
    let back = view().camera.rotation() * Vec3::Z;
    let across = unit(projected(back, Vec3::Y));
    let grabbed = view().on_plane(pixel, Vec3::ZERO, across).unwrap_or_default();
    let raised = view().screen_point_of(grabbed + Vec3::Y * 0.5).unwrap_or_default();
    let mut session = ApplicationSession::for_user(&mut engine);
    let press = pressed(gizmos, ToolGizmoHandle::BisectDepth, pixel);
    let began = session.begin_view_transform(VIEW, press).unwrap_or_else(|error| panic!("{error}"));

    assert!(began, "pressing the arrow starts the drag");
    assert!(session.track_view_transform(VIEW, &view(), moved_to(raised)));
    assert!(session.end_view_transform(VIEW, &view(), true));

    let moved = last_bisect_plane_co(&session.engine);

    assert!((moved.y - 0.5).abs() < 0.05 && moved.x.abs() < 1e-4 && moved.z.abs() < 1e-4, "{moved:?}");

    session.engine.undo().unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(geometry_of(&session.engine), before, "one undo step takes the adjusted bisect back");
}
