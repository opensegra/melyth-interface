use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::sculpt_paint::brush::common_choices::BrushCurvesSculptBrushType;
use melyth_actions::actions_physics::curves_sculpt_action::CurvesSculptAction;
use melyth_actions::actions_sculpt::sculpt_action::SculptAction;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::render_gpu_core::OrbitCamera;
use melyth_application::action_composition::apply_action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_engine_session::view_projection::ViewProjection;
use melyth_interface_orchestrator::size_edit::{SizeEditStart, size_edit_polls, size_edit_start};
use melyth_operators::select_core::engine::engine_core::Engine;

use crate::traced_property_edits::{startup_engine, user_context};

const NEAR: f64 = 1e-4;

fn perform(engine: &mut Engine, action: Action) {
    apply_action(engine, user_context(), action).unwrap_or_else(|error| panic!("{}: {error}", error.kind()));
}

fn started(engine: &mut Engine, operator: OperatorId) -> Option<SizeEditStart> {
    let view = ViewProjection { camera: OrbitCamera::startup(), width_pixels: 1000.0, height_pixels: 800.0 };

    size_edit_start(&*engine.published_snapshot(), operator, &view, 2.0)
}

#[test]
fn the_voxel_size_edit_starts_from_the_mesh_and_the_face_seen() {
    let mut engine = startup_engine();

    assert!(engine.published_snapshot().active_part().is_some());

    let start = started(&mut engine, OperatorId::OBJECT_VOXEL_SIZE_EDIT).unwrap_or_else(|| panic!("a voxel size edit"));

    assert!(start.target.to_string().ends_with(".remesh_voxel_size"), "{}", start.target);
    assert!((start.range[1] - 1.0).abs() < NEAR, "{:?}", start.range);
    assert!((start.range[0] - 0.002).abs() < NEAR, "{:?}", start.range);
    assert!((start.initial - 0.1).abs() < NEAR, "{}", start.initial);
}

#[test]
fn the_detail_size_edit_needs_dynamic_topology() {
    let mut engine = startup_engine();

    perform(&mut engine, Action::Object(ObjectAction::ToggleSculptMode));

    let polls = |engine: &mut Engine, operator| size_edit_polls(&*engine.published_snapshot(), operator);

    assert!(!polls(&mut engine, OperatorId::SCULPT_DYNTOPO_DETAIL_SIZE_EDIT));
    assert!(polls(&mut engine, OperatorId::OBJECT_VOXEL_SIZE_EDIT));
    assert_eq!(started(&mut engine, OperatorId::SCULPT_DYNTOPO_DETAIL_SIZE_EDIT), None);

    perform(&mut engine, Action::Sculpt(SculptAction::DynamicTopologyToggle));

    let start = started(&mut engine, OperatorId::SCULPT_DYNTOPO_DETAIL_SIZE_EDIT)
        .unwrap_or_else(|| panic!("a detail size edit"));

    assert_eq!(start.range, [0.5, 40.0]);
}

#[test]
fn the_minimum_distance_edit_is_only_for_the_density_brush() {
    let mut engine = startup_engine();

    perform(&mut engine, Action::ObjectAdd(ObjectAddAction::AddEmptyHair { name: None }));
    perform(&mut engine, Action::CurvesSculpt(CurvesSculptAction::SculptmodeToggle));

    assert_eq!(started(&mut engine, OperatorId::SCULPT_CURVES_MIN_DISTANCE_EDIT), None);

    perform(
        &mut engine,
        Action::CurvesSculpt(CurvesSculptAction::SetTool { tool: BrushCurvesSculptBrushType::Density }),
    );

    let start = started(&mut engine, OperatorId::SCULPT_CURVES_MIN_DISTANCE_EDIT)
        .unwrap_or_else(|| panic!("a minimum distance edit"));

    assert_eq!(
        start.target.to_string(),
        "scene.tool_settings.curves_sculpt.brush.curves_sculpt_settings.minimum_distance"
    );
    assert!((start.initial - 0.01).abs() < NEAR, "{}", start.initial);
    assert!(start.dotted_brush.is_some());
}
