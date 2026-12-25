use crate::hosted_engine::engine_of;
use melyth_action_values::animation_core_values::keying_targets::KeyTarget;
use melyth_action_values::io::export::property::{PropertyPath, PropertyValue};
use melyth_action_values::rigging::mesh_marker_operations::ShapeKeyOperation;
use melyth_actions::actions_animation::animation_actions::AnimationAction;
use melyth_actions::data::data_actions::data_action::DataAction;
use melyth_actions::object::object_data_actions::object_data_action::ObjectDataAction;
use melyth_actions::operator_ids::Action;
use melyth_application::action_composition::apply_action;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::started_engine_host;
use melyth_document_tools::history::execute::Source;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_editor_snapshots::melyth_animation_editors_commands::apply_animation_editors_property;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editor_paths::{ACTION_MANUAL_RANGE, SHAPE_KEY_VALUE, SHOW_CURSOR};
use melyth_operators::action_context::ActionContext;

const CUBE_LOCATION: &str = "objects[\"Cube\"].location";
const AREA: &str = "area.1";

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
fn the_dope_sheet_manual_range_row_reaches_the_action_in_one_undo_step() {
    let mut melyth = keyed_cube();
    let undo_steps = engine_of(&mut melyth).history.undo_history.pushed;
    let edited = apply_animation_editors_property(
        &mut melyth,
        AnimationEditorKind::DopeSheet,
        AREA,
        ACTION_MANUAL_RANGE,
        (&ShownValue::Flag(true), None),
    );

    assert!(edited.applied, "the Manual Frame Range row reaches the active action");
    assert_eq!(engine_of(&mut melyth).history.undo_history.pushed, undo_steps + 1, "one edit is one undo step");
}

#[test]
fn the_graph_show_cursor_row_stores_the_editor_setting_without_an_undo_step() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let undo_steps = engine_of(&mut melyth).history.undo_history.pushed;
    let edited = apply_animation_editors_property(
        &mut melyth,
        AnimationEditorKind::Graph,
        AREA,
        SHOW_CURSOR,
        (&ShownValue::Flag(false), None),
    );

    assert!(!edited.changed_preferences.stored.is_empty(), "the row stores the editor's Show Cursor setting");
    assert_eq!(engine_of(&mut melyth).history.undo_history.pushed, undo_steps, "an editor setting is not an undo step");
}

#[test]
fn the_dope_sheet_shape_key_value_row_reaches_the_active_key_in_one_undo_step() {
    let mut melyth = keyed_cube();
    let project = &engine_of(&mut melyth).document.project;
    let owner = project
        .selection()
        .active
        .and_then(|part| project.shape_key_owner_of(part))
        .unwrap_or_else(|| panic!("the active cube takes shape keys"));

    for operation in [
        ShapeKeyOperation::Add { from_mix: false },
        ShapeKeyOperation::Add { from_mix: false },
        ShapeKeyOperation::SetActive { index: 1 },
    ] {
        let edited = Action::ObjectData(ObjectDataAction::EditShapeKeys { owner, operation });

        apply_action(engine_of(&mut melyth), user(), edited).unwrap_or_else(|error| panic!("{error}"));
    }

    let undo_steps = engine_of(&mut melyth).history.undo_history.pushed;
    let edited = apply_animation_editors_property(
        &mut melyth,
        AnimationEditorKind::DopeSheet,
        AREA,
        SHAPE_KEY_VALUE,
        (&ShownValue::Real(0.25), None),
    );
    let engine = engine_of(&mut melyth);
    let shown = engine.document.project.shape_keys_of(owner).map(|keys| keys.keys[1].value);

    assert!(edited.applied, "the Value row reaches the active shape key");
    assert_eq!(shown, Some(0.25));
    assert_eq!(engine.history.undo_history.pushed, undo_steps + 1, "one edit is one undo step");
}
