use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::operator_call::OperatorCall;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::started_engine_host;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::ffi_screen::melyth_screen_app_operators::{
    app_operator_outcome, entered_workspace, ran_app_operator,
};
use melyth_hosting::interface_orchestrator::operator_calls::knows;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::screen::melyth_screen_operator::OperatorEventOutcome;
use melyth_interface::window_bars::workspace_operation::WorkspaceOperation;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_screen_values::workspace::workspace_shelf::WorkspaceShelf;

#[test]
fn an_operator_no_region_handles_is_run_from_the_ported_table() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    assert!(
        knows(OperatorId::OBJECT_SHADE_SMOOTH, &OperatorCall::default()),
        "the ported table is not reachable from here"
    );
    assert!(
        ran_app_operator(&mut melyth, &PressedOperation::of_operator(OperatorId::OBJECT_SHADE_SMOOTH), None),
        "the table operator did not run"
    );
    assert!(
        !ran_app_operator(&mut melyth, &PressedOperation::EditorTypeMenu, None),
        "a press that is not an operator must not claim to have run"
    );
}

#[test]
fn a_performed_operator_consumes_the_press_and_a_path_pick_with_nothing_under_it_passes_it_through() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let smooth = PressedOperation::of_operator(OperatorId::OBJECT_SHADE_SMOOTH);
    let path_pick = PressedOperation::of_operator(OperatorId::MESH_SHORTEST_PATH_PICK);

    assert_eq!(app_operator_outcome(&mut melyth, &smooth, None), OperatorEventOutcome::Finished);
    assert_eq!(
        app_operator_outcome(&mut melyth, &path_pick, None),
        OperatorEventOutcome::PassedThrough,
        "a path pick with nothing under the pointer passes the press on, as the reference's invoke does"
    );
}

#[test]
fn a_click_select_passes_the_press_through_even_when_it_selected() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let select = PressedOperation::of_operator(OperatorId::VIEW3D_SELECT);
    let outcome = app_operator_outcome(&mut melyth, &select, None);

    assert_eq!(outcome, OperatorEventOutcome::PassedThrough);
    assert!(!OperatorEventOutcome::FinishedPassingThrough.consumes_drag(), "Tweak's select must leave the drag");
    assert!(OperatorEventOutcome::FinishedPassingThrough.consumes_click());
    assert!(OperatorEventOutcome::Finished.consumes_drag() && OperatorEventOutcome::Finished.consumes_click());
    assert!(!OperatorEventOutcome::PassedThrough.consumes_click());
}

#[test]
fn deleting_the_other_workspaces_keeps_and_enters_the_one_whose_tab_was_opened() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let shelved =
        |melyth: &MelythEngine| WorkspaceShelf::shelved_ids(&melyth.engine.published_snapshot().view().workspace_pins);
    let kept = shelved(&melyth).last().cloned().unwrap_or_else(|| panic!("a new project shelves workspaces"));
    let delete = |workspace: &str| {
        PressedOperation::Workspace(WorkspaceOperation::DeleteOthers { workspace: workspace.to_owned() })
    };

    assert_ne!(entered_workspace(&melyth), Some(kept.clone()));
    assert!(!ran_app_operator(&mut melyth, &delete("no such workspace"), None));
    assert!(ran_app_operator(&mut melyth, &delete(&kept), None));
    assert_eq!(entered_workspace(&melyth), Some(kept.clone()));
    assert!(ran_app_operator(&mut melyth, &delete(&kept), None), "nothing left to delete is not a failure");
}
