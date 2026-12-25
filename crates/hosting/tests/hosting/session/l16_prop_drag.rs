use melyth_application::engine_host::hosted_project_of;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::{hosted_engine_of, started_engine_host};
use melyth_operators::select_core::engine::engine_core::Engine;
use glam::Vec3;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::part_selection::RegionSelect;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_engine_library as _;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::ffi_viewport_chrome::l16_prop_drag::{PropDragGesture, PropDragView, drag_prop, dragged_prop};
use melyth_interface::view_state::l16_tools_host_state::L16ToolsHostState;
use melyth_interface::viewport_chrome::chrome_command::GesturePhase;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_engine_session::view_projection::ViewProjection;

fn engine_of(melyth: &mut MelythEngine) -> &mut Engine {
    hosted_engine_of(melyth.engine.as_mut()).unwrap_or_else(|| panic!("the application engine"))
}

fn applied(melyth: &mut MelythEngine, action: Action) {
    apply_action(engine_of(melyth), ActionContext { window: None, source: Source::User }, action)
        .unwrap_or_else(|error| panic!("{error}"));
}

fn cube_with_mug_on_top() -> (MelythEngine, PartId, PartId) {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    applied(
        &mut melyth,
        Action::ObjectAdd(ObjectAddAction::AddCube {
            size_metres: Some(0.5),
            generate_uvs: Default::default(),
            name: Some("Mug".to_owned()),
            align: Default::default(),
            location_metres: Some([0.0, 0.0, 1.25]),
            reference_euler_radians: Default::default(),
            scale: Default::default(),
        }),
    );

    let project = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine");
    let named = |name: &str| project.parts().iter().find(|part| part.name == name).map(|part| part.id);
    let (Some(cube), Some(mug)) = (named("Cube"), named("Mug")) else { panic!("the cube and the mug exist") };

    applied(
        &mut melyth,
        Action::Object(ObjectAction::SelectParts {
            parts: vec![cube.0],
            mode: RegionSelect::Set,
            gesture: None,
            tool: None,
        }),
    );
    assert_eq!(
        hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").selection().active,
        Some(cube)
    );

    (melyth, cube, mug)
}

fn location_of(melyth: &MelythEngine, part: PartId) -> Vec3 {
    melyth
        .engine
        .project()
        .part(part)
        .map(|found| Vec3::from(found.transform.translation_metres))
        .unwrap_or_else(|| panic!("the part"))
}

fn dragged_one_metre_along_x(melyth: &mut MelythEngine, state: &mut L16ToolsHostState, held_shift: bool) -> bool {
    let view = PropDragView {
        projection: ViewProjection { camera: Default::default(), width_pixels: 1024.0, height_pixels: 768.0 },
        pixels_per_point: 1.0,
    };
    let pixel_of = |world: Vec3| {
        view.projection.screen_point_of(world).unwrap_or_else(|| panic!("{world} is on screen")).to_array()
    };
    let (start, middle, end) = (pixel_of(Vec3::ZERO), pixel_of(Vec3::X * 0.5), pixel_of(Vec3::X));
    let gesture = |phase, point| PropDragGesture { phase, point, held_shift };

    assert!(!dragged_prop(melyth, state, &view, gesture(GesturePhase::Begin, start)));
    assert!(!dragged_prop(melyth, state, &view, gesture(GesturePhase::Move, middle)));
    assert_eq!(
        state.view.prop_drag_markers.len(),
        if held_shift { 1 } else { 2 },
        "the held part and what it carries are shown while dragging"
    );

    dragged_prop(melyth, state, &view, PropDragGesture { phase: GesturePhase::End, point: end, held_shift: false })
}

#[test]
fn a_drag_over_the_ground_moves_the_cube_and_the_mug_on_it_in_one_undo_step() {
    let (mut melyth, cube, mug) = cube_with_mug_on_top();
    let (cube_start, mug_start) = (location_of(&melyth, cube), location_of(&melyth, mug));
    let steps = engine_of(&mut melyth).history.undo_history.position();
    let mut state = L16ToolsHostState::default();

    assert!(dragged_one_metre_along_x(&mut melyth, &mut state, false));

    let cube_offset = location_of(&melyth, cube) - cube_start;

    assert!((cube_offset.x - 1.0).abs() < 1e-3, "the cube follows the pointer one metre along X: {cube_offset}");
    assert!((location_of(&melyth, mug) - mug_start - cube_offset).length() < 1e-4, "the mug rides along");
    assert!(state.prop_drag.is_none() && state.view.prop_drag_markers.is_empty());
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
    assert_eq!(engine_of(&mut melyth).history.undo_history.next_undo().map(|(label, _)| label), Some("Drag Prop With Support"));
}

#[test]
fn shift_during_the_drag_leaves_the_mug_behind_and_a_drag_without_a_view_changes_nothing() {
    let (mut melyth, cube, mug) = cube_with_mug_on_top();
    let (cube_start, mug_start) = (location_of(&melyth, cube), location_of(&melyth, mug));
    let mut state = L16ToolsHostState::default();

    assert!(dragged_one_metre_along_x(&mut melyth, &mut state, true));
    assert!((location_of(&melyth, cube) - cube_start).x > 0.99);
    assert_eq!(location_of(&melyth, mug), mug_start);

    let steps = engine_of(&mut melyth).history.undo_history.position();
    let mut unbound = L16ToolsHostState::default();
    let gesture = PropDragGesture { phase: GesturePhase::Begin, point: [10.0, 10.0], held_shift: false };

    assert!(!drag_prop(&mut melyth, &mut unbound, gesture));
    assert!(unbound.prop_drag.is_none());
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps);
}
