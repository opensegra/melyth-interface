use melyth_actions::interface::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::press_plan::PressStep;
use melyth_application::action_composition::apply_action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::animation_editors::animation_editor_paths::DRIVER_EXPRESSION;
use melyth_interface::animation_editors::driver_popover_form::{driver_popover_form, driver_popover_plan};
use melyth_interface::operations::property_animation::PropertyAnimation;
use melyth_interface::popup::popup_reply::PickedValue;
use melyth_interface::region::property_animation_rows::property_animation_facts;
use melyth_interface::region::property_curves::{driver_reference_of, property_animation_action};
use melyth_operators::select_core::engine::engine_core::Engine;

use crate::traced_property_edits::{startup_engine, user_context};

const CUBE_HEIGHT: &str = "objects[\"Cube\"].location[2]";

fn perform(engine: &mut Engine, action: Action) {
    apply_action(engine, user_context(), action).unwrap_or_else(|error| panic!("{}: {error}", error.kind()));
}

fn expression_of(engine: &mut Engine) -> String {
    let snapshot = engine.published_snapshot();
    let reference = driver_reference_of(&*snapshot, CUBE_HEIGHT).unwrap_or_else(|| panic!("the height is driven"));

    snapshot
        .animated_curve(&reference)
        .and_then(|curve| curve.driver.as_ref())
        .map(|driver| driver.expression.clone())
        .unwrap_or_else(|| panic!("the curve has a driver"))
}

#[test]
fn a_driver_popover_edit_reaches_the_driver_in_one_undo_step() {
    let mut engine = startup_engine();

    assert_eq!(driver_reference_of(&*engine.published_snapshot(), CUBE_HEIGHT), None);

    let added = property_animation_action(CUBE_HEIGHT, PropertyAnimation::AddDriver)
        .unwrap_or_else(|| panic!("Add Driver has an action"));

    perform(&mut engine, Action::Animation(added));

    let snapshot = engine.published_snapshot();
    let before = expression_of(&mut engine);
    let reference = driver_reference_of(&*snapshot, CUBE_HEIGHT).unwrap_or_else(|| panic!("the height is driven"));
    let typed = PickedValue::Text("var * 2".to_owned());

    assert!(property_animation_facts(&*snapshot, CUBE_HEIGHT).driven);
    assert!(driver_popover_form(&*snapshot, CUBE_HEIGHT, &reference).is_some());

    let plan = driver_popover_plan(&*snapshot, &reference, DRIVER_EXPRESSION, &typed)
        .unwrap_or_else(|| panic!("a typed expression has a plan"));

    for step in plan.steps {
        let PressStep::Act(action) = step else { panic!("a driver edit is an action") };

        perform(&mut engine, *action);
    }

    assert_eq!(expression_of(&mut engine), "var * 2");

    perform(&mut engine, Action::Interface(InterfaceAction::Undo));

    assert_eq!(expression_of(&mut engine), before);
}
