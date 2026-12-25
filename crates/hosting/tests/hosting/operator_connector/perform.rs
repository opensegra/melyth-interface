use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::OperatorSide;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::operator_call::{OperatorCall, OperatorOutcome};
use melyth_action_values::operator_connection::operator_place::OperatorPlace;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::hosted_project_of;
use melyth_application::engine_host::started_engine_host;
use melyth_engine_library as _;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::operator_connector::{knows, perform, prepare_operators};
use melyth_interface::operations::operator_routes::OperatorHost;

#[test]
fn a_cube_added_through_perform_is_a_new_part_at_the_given_location() {
    prepare_operators(OperatorHost::Melyth, &[]);

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let parts_before = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").parts().len();
    let place = OperatorPlace { location: Some([1.0, 2.0, 3.0]), ..OperatorPlace::default() };

    let outcome = perform(
        &mut melyth,
        OperatorId::MESH_PRIMITIVE_CUBE_ADD,
        &OperatorCall { choice: &OperatorChoice::default(), place, values: &[] },
    );

    assert_eq!(outcome, OperatorOutcome::Performed);
    assert_eq!(
        hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").parts().len(),
        parts_before + 1
    );
}

#[test]
fn an_operator_whose_readiness_fails_is_blocked_and_changes_nothing() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let parts_before = hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").parts().len();

    let outcome = perform(&mut melyth, OperatorId::ARMATURE_ASSIGN_TO_COLLECTION, &OperatorCall::default());

    assert!(matches!(outcome, OperatorOutcome::Blocked(_)), "{outcome:?}");
    assert_eq!(
        hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").parts().len(),
        parts_before
    );
}

#[test]
fn an_operator_without_a_performer_says_so_with_its_side() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    assert!(!knows(OperatorId::VIEW3D_NDOF_ORBIT, &OperatorCall::default()));
    assert_eq!(
        perform(&mut melyth, OperatorId::VIEW3D_NDOF_ORBIT, &OperatorCall::default()),
        OperatorOutcome::NoPerformer(OperatorSide::Interface)
    );
}
