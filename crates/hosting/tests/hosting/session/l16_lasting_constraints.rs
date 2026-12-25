use melyth_application::engine_host::hosted_project_of;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::{hosted_engine_of, started_engine_host};
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_action_values::rigging::geometric_constraint_kind::GeometricConstraintKind;
use melyth_action_values::rigging::part_selection::RegionSelect;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_engine_library as _;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::ffi_viewport_chrome::l16_form_commands::applied_l16_form;
use melyth_interface::view_state::l16_tools_host_state::L16ToolsHostState;
use melyth_interface::viewport_chrome::l16_form_command::L16FormCommand;
use melyth_interface::viewport_chrome::l16_tool_layout::l16_object_choices_of;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_operators::lasting_part_constraints::lasting_constraint_pairs;

fn engine_of(melyth: &mut MelythEngine) -> &mut Engine {
    hosted_engine_of(melyth.engine.as_mut()).unwrap_or_else(|| panic!("the application engine"))
}

#[test]
fn a_constraint_choice_shows_for_two_selected_and_adds_a_lasting_pair_driven_by_the_active() {
    let mut panels = ViewportPanelsSnapshot::default();

    panels.l16_tools.constraint_pair_ready = true;

    let labels: Vec<String> = l16_object_choices_of(&panels).into_iter().map(|choice| choice.option.label).collect();

    for kind in GeometricConstraintKind::ALL {
        assert!(labels.contains(&format!("Constraint · {} to Active", kind.label())), "{labels:?}");
    }

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    apply_action(
        engine_of(&mut melyth),
        ActionContext { window: None, source: Source::User },
        Action::ObjectAdd(ObjectAddAction::AddCube {
            size_metres: Some(1.0),
            generate_uvs: Default::default(),
            name: Some("Crate".to_owned()),
            align: Default::default(),
            location_metres: Some([3.0, 0.0, 0.0]),
            reference_euler_radians: Default::default(),
            scale: Default::default(),
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"));

    let project = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine");
    let named = |name: &str| project.parts().iter().find(|part| part.name == name).map(|part| part.id);
    let (Some(cube), Some(crate_part)) = (named("Cube"), named("Crate")) else { panic!("the cube and the crate exist") };

    apply_action(
        engine_of(&mut melyth),
        ActionContext { window: None, source: Source::User },
        Action::Object(ObjectAction::SelectParts { parts: vec![cube.0, crate_part.0], mode: RegionSelect::Set, gesture: None, tool: None }),
    )
    .unwrap_or_else(|error| panic!("{error}"));

    let Some(active) = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").selection().active
    else {
        panic!("a part is active")
    };

    let other = if active == cube { crate_part } else { cube };
    let form = L16FormCommand::LastingConstraint { kind: GeometricConstraintKind::FixedDimension };

    assert!(applied_l16_form(&mut melyth, &mut L16ToolsHostState::default(), &form));

    let pairs = lasting_constraint_pairs(hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine"));

    assert_eq!(pairs, vec![(GeometricConstraintKind::FixedDimension, active, other)]);
}
