use crate::hosted_engine::engine_of;
use melyth_action_values::animation_core_values::keying_targets::KeyTarget;
use melyth_action_values::io::export::property::{PropertyPath, PropertyValue};
use melyth_action_values::rigging::part_selection::SelectAllAction;
use melyth_actions::actions_animation::animation_actions::AnimationAction;
use melyth_actions::data::data_actions::data_action::DataAction;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::operator_ids::Action;
use melyth_application::action_composition::apply_action;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::started_engine_host;
use melyth_document_tools::history::execute::Source;
use melyth_hosting::ffi_editor_snapshots::melyth_timeline_snapshot::apply_timeline_operation;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::timeline::melyth_timeline_snapshot::{
    marked_keys_of, shows_keys_from_selected_only, timeline_snapshot,
};
use melyth_interface::timeline::timeline_operators::TimelineOperation;
use melyth_operators::action_context::ActionContext;

const CUBE_LOCATION: &str = "objects[\"Cube\"].location";

fn user() -> ActionContext<'static> {
    ActionContext { window: None, source: Source::User }
}

fn keyed_cube() -> MelythEngine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let path = PropertyPath::parse(CUBE_LOCATION).unwrap_or_else(|error| panic!("{error}"));
    let moved = Action::Data(DataAction::SetProperty {
        path,
        value: PropertyValue::Floats(vec![1.0, 0.0, 0.0]),
        scope: Default::default(),
        gesture: Default::default(),
    });
    let keyed = Action::Animation(AnimationAction::InsertKeyframes {
        target: KeyTarget::Property { path: CUBE_LOCATION.to_owned(), all: true },
    });

    apply_action(engine_of(&mut melyth), user(), moved).unwrap_or_else(|error| panic!("{error}"));
    apply_action(engine_of(&mut melyth), user(), keyed).unwrap_or_else(|error| panic!("{error}"));

    melyth
}

#[test]
fn only_show_selected_is_on_at_first_and_lists_the_selected_cube_s_keys() {
    let mut melyth = keyed_cube();
    let snapshot = melyth.engine.published_snapshot();

    assert!(shows_keys_from_selected_only(&*snapshot), "the reference's scene shows only the selected objects' keys");
    assert!(timeline_snapshot(&*snapshot, "timeline", None).shows_keys_from_selected_only);
    assert!(!marked_keys_of(&*snapshot, false).is_empty(), "the keyed cube is selected, so its keys are drawn");
}

#[test]
fn the_view_menu_toggle_is_one_undo_step_and_lists_every_object_s_keys_when_off() {
    let mut melyth = keyed_cube();

    let deselected = Action::Object(ObjectAction::SelectAll { operation: SelectAllAction::Deselect });

    apply_action(engine_of(&mut melyth), user(), deselected).unwrap_or_else(|error| panic!("{error}"));

    let undo_steps = engine_of(&mut melyth).history.undo_history.pushed;

    assert!(apply_timeline_operation(&mut melyth, TimelineOperation::ToggleKeysFromSelectedOnly));
    assert_eq!(
        engine_of(&mut melyth).history.undo_history.pushed,
        undo_steps + 1,
        "a scene property edit is one undo step"
    );

    let every_object = melyth.engine.published_snapshot();

    assert!(!shows_keys_from_selected_only(&*every_object));
    assert!(
        !marked_keys_of(&*every_object, false).is_empty(),
        "with the switch off the unselected cube's keys are drawn"
    );

    assert!(apply_timeline_operation(&mut melyth, TimelineOperation::ToggleKeysFromSelectedOnly));

    let selected_only = melyth.engine.published_snapshot();

    assert!(shows_keys_from_selected_only(&*selected_only));
    assert!(marked_keys_of(&*selected_only, false).is_empty(), "with the switch on nothing selected draws no keys");
}
