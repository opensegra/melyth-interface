use melyth_application::engine_host::hosted_project_of;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::{hosted_engine_of, started_engine_host};
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::rigging::instancing::InstanceType;
use melyth_actions::object::ObjectAddAction;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_engine_library as _;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::ffi_viewport_chrome::l16_form_commands::applied_l16_form;
use melyth_interface::view_state::l16_tools_host_state::L16ToolsHostState;
use melyth_interface::viewport_chrome::l16_form_command::L16FormCommand;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_operators::rule_based_scatter::{SCATTER_LABEL, scatter_object_count_of};

fn engine_of(melyth: &mut MelythEngine) -> &mut Engine {
    hosted_engine_of(melyth.engine.as_mut()).unwrap_or_else(|| panic!("the application engine"))
}

#[test]
fn the_scatter_choice_places_the_selected_cube_on_the_active_ground_in_one_step() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let mut state = L16ToolsHostState::default();
    let cube = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .active
        .unwrap_or_else(|| panic!("the startup cube"));

    assert!(!applied_l16_form(&mut melyth, &mut state, &L16FormCommand::ScatterSelected { count: 200 }));

    apply_action(
        engine_of(&mut melyth),
        ActionContext { window: None, source: Source::User },
        Action::ObjectAdd(ObjectAddAction::AddPlane {
            size_metres: Some(40.0),
            generate_uvs: Default::default(),
            name: Some("Ground".to_owned()),
            align: Default::default(),
            location_metres: Default::default(),
            reference_euler_radians: Default::default(),
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"));

    let ground = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .active
        .unwrap_or_else(|| panic!("the ground"));

    engine_of(&mut melyth)
        .execute(Command::SetSelection { selected: vec![cube, ground], active: Some(ground) }, Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(scatter_object_count_of(melyth.engine.published_snapshot().as_ref()), 1);

    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::ScatterSelected { count: 200 }));

    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps + 1);
    assert_eq!(engine_of(&mut melyth).history.undo_history.next_undo().map(|(label, _)| label), Some(SCATTER_LABEL));

    let project = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine");
    let instancer = project.parts().iter().find(|part| part.instancing.instance_type == InstanceType::Faces);

    assert!(instancer.is_some_and(|found| project.parts().iter().any(|child| child.parent == Some(found.id))));
}
