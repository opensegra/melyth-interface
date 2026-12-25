use std::num::NonZeroU32;

use glam::{Vec2, Vec3};
use melyth_action_values::io::export::property::{PropertyPath, PropertyValue};
use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::render_gpu_core::OrbitCamera;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_session::ApplicationSession;
use melyth_engine_session::transform_session::{
    TransformPress, TransformSession, TransformStart, TransformTrack, TransformViewInputs,
};
use melyth_engine_session::view_core_session::ViewCoreSession;
use melyth_engine_session::view_gizmo_inputs::ViewGizmoInputs;
use melyth_engine_session::tool_gizmo_values::ToolGizmoHandle;
use melyth_engine_session::view_gizmo_handles::{
    CageHandle, CameraGizmoHandle, GizmoHandle, GizmoMode, GizmoPart, NodeGizmoHandle, NodeGizmoPart,
};
use melyth_engine_session::view_gizmo_part::{GizmoTooltipSource, ViewGizmoPart};
use melyth_engine_session::view_gizmo_settings::ViewGizmos;
use melyth_engine_session::view_projection::ViewProjection;
use melyth_engine_session::view_session_ids::ViewId;
use melyth_interface_orchestrator::open_eyedropper::{EyedropperSample, OpenEyedropper};
use melyth_operators::properties_property_tools::property_access::engine::PropertyReads;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::stroke_view_state::StrokeViewState;
use melyth_render::view_draw_session::ViewDrawSession;

const VIEW: ViewId = ViewId(NonZeroU32::MIN);
const FOCUS_DISTANCE: &str = r#"cameras["Camera"].dof.focus_distance"#;
const WORLD_COLOUR: &str = r#"worlds["World"].color"#;

fn path(text: &str) -> PropertyPath {
    PropertyPath::parse(text).unwrap_or_else(|error| panic!("{error}"))
}

fn started_engine() -> Engine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    Engine::startup()
}

fn projection() -> ViewProjection {
    ViewProjection { camera: OrbitCamera::startup(), width_pixels: 400.0, height_pixels: 300.0 }
}

fn object_move_gizmo() -> ViewGizmoInputs {
    let settings = ViewGizmos { object_translate: true, ..ViewGizmos::default() };

    ViewGizmoInputs {
        projection: projection(),
        settings,
        shown: settings.transform_gizmo(None),
        shows_cage: false,
        shows_viewer: false,
        pixels_per_point: 1.0,
    }
}

fn gizmo_press(inputs: &ViewGizmoInputs, part: GizmoPart, centre: Vec2) -> TransformPress {
    let Some(shown) = inputs.shown else { panic!("the object move gizmo is shown") };

    TransformPress {
        start: TransformStart::Gizmo { part, shown },
        pixel: centre,
        gesture: 1,
        inputs: TransformViewInputs {
            projection: inputs.projection,
            grid_metres: 1.0,
            sees_through: false,
            curve_handles_hidden: false,
            gizmos: inputs.settings,
        },
    }
}

#[test]
fn a_colour_eyedropper_sets_the_sampled_colour_in_one_undo_step_and_a_cancel_changes_nothing() {
    let mut engine = started_engine();
    let opened = OpenEyedropper::begin(
        &ApplicationSession::for_user(&mut engine),
        OperatorId::UI_EYEDROPPER_COLOR,
        path(WORLD_COLOUR),
    )
    .unwrap_or_else(|| panic!("the world colour takes a colour eyedropper"));
    let recorded = engine.history.undo_history.steps_recorded();
    let performed = opened
        .finish(&mut ApplicationSession::for_user(&mut engine), EyedropperSample::DisplayColour([1.0, 0.5, 0.0]))
        .unwrap_or_else(|| panic!("a colour sample sets the colour"))
        .unwrap_or_else(|error| panic!("{error}"));
    let reading = engine.property(&path(WORLD_COLOUR)).unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(engine.history.undo_history.steps_recorded() - recorded, 1);
    assert!(!performed.changed().is_empty(), "setting the colour publishes its keys");
    assert!(matches!(
        reading.value,
        Some(PropertyValue::Floats(channels)) if (channels[0] - 1.0).abs() < 1e-6 && channels[2].abs() < 1e-6
    ));

    let reopened = OpenEyedropper::begin(
        &ApplicationSession::for_user(&mut engine),
        OperatorId::UI_EYEDROPPER_COLOR,
        path(WORLD_COLOUR),
    );
    let steps = engine.history.undo_history.steps_recorded();

    assert!(reopened.and_then(OpenEyedropper::cancel).is_some());
    assert_eq!(engine.history.undo_history.steps_recorded(), steps);
}

#[test]
fn a_depth_eyedropper_sets_the_focus_distance_to_the_surface_under_the_pixel() {
    let mut engine = started_engine();
    let opened = OpenEyedropper::begin(
        &ApplicationSession::for_user(&mut engine),
        OperatorId::UI_EYEDROPPER_DEPTH,
        path(FOCUS_DISTANCE),
    )
    .unwrap_or_else(|| panic!("the focus distance takes a depth eyedropper"));
    let over_the_cube = EyedropperSample::ViewPixel { x: 200, y: 150, width: 400, height: 300 };
    let recorded = engine.history.undo_history.steps_recorded();

    opened
        .finish(&mut ApplicationSession::for_user(&mut engine), over_the_cube)
        .unwrap_or_else(|| panic!("the cube is under the centre"))
        .unwrap_or_else(|error| panic!("{error}"));

    let reading = engine.property(&path(FOCUS_DISTANCE)).unwrap_or_else(|error| panic!("{error}"));
    let session = ApplicationSession::for_user(&mut engine);

    assert!(matches!(reading.value, Some(PropertyValue::Float(depth)) if depth > 0.0));
    assert!(OpenEyedropper::begin(&session, OperatorId::UI_EYEDROPPER_DEPTH, path(WORLD_COLOUR)).is_none());
    assert!(OpenEyedropper::begin(&session, OperatorId::UI_EYEDROPPER_COLOR, path(FOCUS_DISTANCE)).is_none());
    assert_eq!(engine.history.undo_history.steps_recorded() - recorded, 1);
}

#[test]
fn the_object_gizmo_is_drawn_hit_and_dragged_through_the_session_as_one_undo_step() {
    let mut engine = started_engine();
    let inputs = object_move_gizmo();
    let centre = inputs
        .projection
        .screen_point_of(Vec3::ZERO)
        .unwrap_or_else(|| panic!("the startup cube's origin is in front of the camera"));
    let mut session = ApplicationSession::for_user(&mut engine);
    let (lines, _) = session.view_gizmo_strokes(VIEW, &inputs, None);
    let hit = session.view_gizmo_at(VIEW, &inputs, centre, 6.0);

    assert!(!lines.is_empty(), "the selected cube shows its move gizmo");

    let Some(ViewGizmoPart::Transform(part)) = hit else {
        panic!("the gizmo's centre is a move handle, found {hit:?}");
    };

    let recorded = session.engine.history.undo_history.steps_recorded();
    let began = session
        .begin_view_transform(VIEW, gizmo_press(&inputs, part, centre))
        .unwrap_or_else(|error| panic!("{error}"));
    let track = TransformTrack { pixel: Some(centre + Vec2::new(40.0, 0.0)), snaps: false, precise: false };

    assert!(began, "pressing the handle starts the move");

    session.track_view_transform(VIEW, &inputs.projection, track);

    assert!(session.end_view_transform(VIEW, &inputs.projection, true));
    assert_eq!(session.engine.history.undo_history.steps_recorded() - recorded, 1, "one undo step");
    assert!(session.transform_running(VIEW).is_none(), "the engine releases the view's drag");
}

#[test]
fn transform_and_camera_parts_keep_apart_through_their_codes() {
    let parts = [
        ViewGizmoPart::Transform(GizmoPart { mode: GizmoMode::Scale, handle: GizmoHandle::Uniform }),
        ViewGizmoPart::Camera(CameraGizmoHandle::Lens),
        ViewGizmoPart::Camera(CameraGizmoHandle::FocusDistance),
        ViewGizmoPart::Cage(CageHandle(26)),
        ViewGizmoPart::Tool(ToolGizmoHandle::SpinStart {
            axis: 2,
            positive: true,
        }),
        ViewGizmoPart::Tool(ToolGizmoHandle::ShearView(3)),
        ViewGizmoPart::Node(NodeGizmoPart {
            gizmo: 70,
            handle: NodeGizmoHandle::Scale(2),
        }),
    ];

    for part in parts {
        assert_eq!(ViewGizmoPart::from_code(part.code()), Some(part));
    }
}

#[test]
fn each_handle_names_the_operator_or_property_its_tooltip_describes() {
    let part = |mode, handle| ViewGizmoPart::Transform(GizmoPart { mode, handle });

    assert_eq!(
        part(GizmoMode::Move, GizmoHandle::Plane(2)).tooltip_source(),
        Some(GizmoTooltipSource::Operator(OperatorId::TRANSFORM_TRANSLATE.idname()))
    );
    assert_eq!(
        part(GizmoMode::Rotate, GizmoHandle::Axis(0)).tooltip_source(),
        Some(GizmoTooltipSource::Operator(OperatorId::TRANSFORM_ROTATE.idname()))
    );
    assert_eq!(
        part(GizmoMode::Rotate, GizmoHandle::Trackball).tooltip_source(),
        Some(GizmoTooltipSource::Operator(OperatorId::TRANSFORM_TRACKBALL.idname()))
    );
    assert_eq!(
        part(GizmoMode::Scale, GizmoHandle::Uniform).tooltip_source(),
        Some(GizmoTooltipSource::Operator(OperatorId::TRANSFORM_RESIZE.idname()))
    );
    assert_eq!(
        ViewGizmoPart::Camera(CameraGizmoHandle::Lens).tooltip_source(),
        Some(GizmoTooltipSource::Property("Camera.lens"))
    );
    assert_eq!(
        ViewGizmoPart::Tool(ToolGizmoHandle::Generic).tooltip_source(),
        None,
        "the generic tool handle runs the tool and has no tooltip of its own, as the reference's button"
    );
}

#[test]
fn closing_a_view_drops_the_drag_and_stroke_state_the_engine_holds_for_it() {
    let mut engine = started_engine();
    let inputs = object_move_gizmo();
    let centre = inputs
        .projection
        .screen_point_of(Vec3::ZERO)
        .unwrap_or_else(|| panic!("the startup cube's origin is in front of the camera"));
    let mut session = ApplicationSession::for_user(&mut engine);

    session.view_gizmo_strokes(VIEW, &inputs, None);

    let hit = session.view_gizmo_at(VIEW, &inputs, centre, 6.0);
    let Some(ViewGizmoPart::Transform(part)) = hit else {
        panic!("the gizmo's centre is a move handle, found {hit:?}");
    };

    let began = session
        .begin_view_transform(VIEW, gizmo_press(&inputs, part, centre))
        .unwrap_or_else(|error| panic!("{error}"));

    assert!(began, "pressing the handle starts the move");

    engine.view.stroke_views.insert(VIEW, StrokeViewState::default());
    ApplicationSession::for_user(&mut engine).keep_open_views(&|view| view == VIEW);

    assert!(ApplicationSession::for_user(&mut engine).transform_running(VIEW).is_some(), "an open view keeps its drag");
    assert!(engine.view.stroke_views.contains_key(&VIEW), "an open view keeps its stroke state");

    ApplicationSession::for_user(&mut engine).keep_open_views(&|_| false);

    assert!(ApplicationSession::for_user(&mut engine).transform_running(VIEW).is_none(), "a closed view's drag is dropped");
    assert!(engine.view.stroke_views.is_empty(), "a closed view's stroke state is dropped");
}
