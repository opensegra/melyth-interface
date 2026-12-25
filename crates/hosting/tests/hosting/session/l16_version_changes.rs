use melyth_application::engine_host::hosted_project_of;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::{hosted_engine_of, started_engine_host};
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::version_change_detail::VersionChangeDetail;
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_engine_library as _;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::ffi_viewport_chrome::l16_form_commands::applied_l16_form;
use melyth_interface::view_state::l16_tools_host_state::L16ToolsHostState;
use melyth_interface::viewport_chrome::l16_form_command::L16FormCommand;
use melyth_io_formats::project_core::project_package::write_staging::write_project_package;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;

fn engine_of(melyth: &mut MelythEngine) -> &mut Engine {
    hosted_engine_of(melyth.engine.as_mut()).unwrap_or_else(|| panic!("the application engine"))
}

fn saved_then_edited() -> MelythEngine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let folder = std::env::temp_dir().join(format!("melyth-version-changes-{}", std::process::id()));
    let package = folder.join("Away.melyth");

    std::fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("{error}"));
    write_project_package(
        &package,
        hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine"),
        &[],
        0,
    )
    .unwrap_or_else(|error| panic!("{error}"));
    engine_of(&mut melyth).document.path = Some(package);

    let cube = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .selection()
        .active
        .unwrap_or_else(|| panic!("the start-up cube is active"));
    let mut transform = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .part(cube)
        .map(|part| part.transform)
        .unwrap_or_else(|| panic!("the cube"));

    transform.translation_metres[0] += 1.5;
    engine_of(&mut melyth)
        .execute(Command::SetTransform { part: cube, transform }, Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));
    apply_action(
        engine_of(&mut melyth),
        ActionContext { window: None, source: Source::User },
        Action::ObjectAdd(ObjectAddAction::AddCube {
            size_metres: Some(0.5),
            generate_uvs: Default::default(),
            name: Some("Crate".to_owned()),
            align: Default::default(),
            location_metres: Some([4.0, 0.0, 0.0]),
            reference_euler_radians: Default::default(),
            scale: Default::default(),
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"));

    melyth
}

fn shown_lines(melyth: &mut MelythEngine, state: &mut L16ToolsHostState, detail: VersionChangeDetail) -> Vec<String> {
    assert!(applied_l16_form(melyth, state, &L16FormCommand::ShowVersionChanges { detail }));

    state.view.version_changes.iter().map(|row| row.line.clone()).collect()
}

#[test]
fn changes_since_the_saved_file_read_at_three_details_and_mark_a_region_for_each_changed_part() {
    let mut melyth = saved_then_edited();
    let mut state = L16ToolsHostState::default();
    let steps = engine_of(&mut melyth).history.undo_history.position();

    assert_eq!(
        shown_lines(&mut melyth, &mut state, VersionChangeDetail::Overview),
        ["1 changed · 1 added · 0 removed"]
    );
    assert_eq!(state.view.version_changes[0].part, None, "the overview row opens the per-part list");
    assert_eq!(shown_lines(&mut melyth, &mut state, VersionChangeDetail::PerPart), ["Cube: moved", "Crate: added"]);
    assert_eq!(
        shown_lines(&mut melyth, &mut state, VersionChangeDetail::EveryChange),
        ["Cube: moved 1.50 m", "Crate: added"]
    );
    assert_eq!(state.version_change_regions.len(), 2, "the moved cube and the new crate are each marked");
    assert!(state.view.version_changes.iter().all(|row| row.part.is_some()));
    assert_eq!(engine_of(&mut melyth).history.undo_history.position(), steps, "reading the changes adds no undo step");

    assert!(applied_l16_form(&mut melyth, &mut state, &L16FormCommand::HideVersionChanges));
    assert!(state.view.version_changes.is_empty() && state.version_change_regions.is_empty());
}

#[test]
fn a_project_never_saved_has_no_earlier_version_and_shows_nothing() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let mut state = L16ToolsHostState::default();

    assert!(!applied_l16_form(
        &mut melyth,
        &mut state,
        &L16FormCommand::ShowVersionChanges { detail: VersionChangeDetail::PerPart }
    ));
    assert!(state.view.version_changes.is_empty() && state.version_change_regions.is_empty());
}
