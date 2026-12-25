use melyth_actions::interface::InterfaceAction;
use melyth_application::action_composition::apply_action;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::region::live_property_reading::live_property_of;
use melyth_interface::region::property_press::property_action_of;
use melyth_actions::operator_ids::Action;
use melyth_operators::select_core::engine::engine_core::Engine;

use crate::traced_property_edits::{shown_value, startup_engine, user_context};

const CUBE_LOCK_LOCATION: &str = "objects[\"Cube\"].lock_location";
const CUBE_PARENT_VERTICES: &str = "objects[\"Cube\"].parent_vertices";
const CUBE_PARENT_FACTOR: &str = "objects[\"Cube\"].parent_bone_head_tail_factor";
const CUBE_COLOR: &str = "objects[\"Cube\"].color";
const CUBE_ROTATION_MODE: &str = "objects[\"Cube\"].rotation_mode";
const CUBE_QUATERNION: &str = "objects[\"Cube\"].rotation_quaternion";
const CUBE_AXIS_ANGLE: &str = "objects[\"Cube\"].rotation_axis_angle";
const CUBE_EULER: &str = "objects[\"Cube\"].rotation_euler";
const MESH_AUTO_TEXTURE_SPACE: &str = "meshes[\"Cube\"].use_auto_texspace";
const MESH_TEXTURE_SPACE_LOCATION: &str = "meshes[\"Cube\"].texspace_location";
const MESH_TEXTURE_SPACE_SIZE: &str = "meshes[\"Cube\"].texspace_size";

fn row_edit_keys(engine: &mut Engine, path: &str, edited: ShownValue) -> usize {
    let snapshot = engine.published_snapshot();
    let action = property_action_of(&*snapshot, path, &edited, None)
        .unwrap_or_else(|| panic!("`{path}` builds no action from {edited:?}"));

    apply_action(engine, user_context(), action)
        .unwrap_or_else(|error| panic!("`{path}` set to {edited:?} fails: {error}"))
        .changed()
        .len()
}

fn undo_and_redo(engine: &mut Engine) {
    apply_action(engine, user_context(), Action::Interface(InterfaceAction::Undo))
        .unwrap_or_else(|error| panic!("undo fails: {error}"));
    apply_action(engine, user_context(), Action::Interface(InterfaceAction::Redo))
        .unwrap_or_else(|error| panic!("redo fails: {error}"));
}

#[test]
fn a_boolean_or_whole_number_array_row_sets_typed_elements_from_its_shown_reals() {
    let mut engine = startup_engine();
    let locks = ShownValue::Reals(vec![1.0, 0.0, 0.25]);
    let vertices = ShownValue::Reals(vec![2.75, 0.0, 1.0]);

    assert!(row_edit_keys(&mut engine, CUBE_LOCK_LOCATION, locks) > 0, "the locks publish their key");
    assert_eq!(shown_value(&mut engine, CUBE_LOCK_LOCATION), ShownValue::Reals(vec![1.0, 0.0, 1.0]));

    assert!(row_edit_keys(&mut engine, CUBE_PARENT_VERTICES, vertices) > 0, "the vertices publish their key");
    assert_eq!(shown_value(&mut engine, CUBE_PARENT_VERTICES), ShownValue::Reals(vec![2.0, 0.0, 1.0]));
}

#[test]
fn a_factor_stepped_down_from_its_maximum_publishes_its_key() {
    let mut engine = startup_engine();

    assert_eq!(shown_value(&mut engine, CUBE_PARENT_FACTOR), ShownValue::Real(1.0));
    assert!(row_edit_keys(&mut engine, CUBE_PARENT_FACTOR, ShownValue::Real(0.75)) > 0);
    assert_eq!(shown_value(&mut engine, CUBE_PARENT_FACTOR), ShownValue::Real(0.75));
}

#[test]
fn texture_space_rows_are_disabled_while_auto_texture_space_is_on_and_set_once_it_is_off() {
    let mut engine = startup_engine();

    for path in [MESH_TEXTURE_SPACE_LOCATION, MESH_TEXTURE_SPACE_SIZE] {
        assert!(!live_property_of(&*engine.published_snapshot(), path).settable, "`{path}` is disabled while auto");
    }

    assert!(row_edit_keys(&mut engine, MESH_AUTO_TEXTURE_SPACE, ShownValue::Flag(false)) > 0);

    for path in [MESH_TEXTURE_SPACE_LOCATION, MESH_TEXTURE_SPACE_SIZE] {
        assert!(live_property_of(&*engine.published_snapshot(), path).settable, "`{path}` is enabled once not auto");
    }

    let location = ShownValue::Reals(vec![0.5, 0.0, 0.25]);

    assert!(row_edit_keys(&mut engine, MESH_TEXTURE_SPACE_LOCATION, location.clone()) > 0);
    assert_eq!(shown_value(&mut engine, MESH_TEXTURE_SPACE_LOCATION), location);
}

#[test]
fn an_object_colour_above_one_is_kept_as_the_reference_keeps_it() {
    let mut engine = startup_engine();
    let brighter = ShownValue::Reals(vec![1.25, 0.5, 0.5, 1.0]);

    assert!(row_edit_keys(&mut engine, CUBE_COLOR, brighter.clone()) > 0);
    assert_eq!(shown_value(&mut engine, CUBE_COLOR), brighter);
}

#[test]
fn redoing_a_rotation_restores_the_numbers_that_were_set_in_every_held_rotation_mode() {
    let rotations = [
        ("QUATERNION", CUBE_QUATERNION, vec![1.25, 0.25, 0.25, 0.25]),
        ("AXIS_ANGLE", CUBE_AXIS_ANGLE, vec![0.5, 0.0, 0.0, 2.0]),
        ("ZXY", CUBE_EULER, vec![6.5, 0.0, 0.25]),
    ];

    for (mode, path, numbers) in rotations {
        let mut engine = startup_engine();
        let set = ShownValue::Reals(numbers);

        row_edit_keys(&mut engine, CUBE_ROTATION_MODE, ShownValue::Choice(mode.to_owned()));

        let before = shown_value(&mut engine, path);

        assert!(row_edit_keys(&mut engine, path, set.clone()) > 0, "{mode}: `{path}` publishes its key");
        assert_eq!(shown_value(&mut engine, path), set, "{mode}: `{path}` holds the numbers set");

        apply_action(&mut engine, user_context(), Action::Interface(InterfaceAction::Undo))
            .unwrap_or_else(|error| panic!("{mode}: undo fails: {error}"));

        assert_eq!(shown_value(&mut engine, path), before, "{mode}: undo restores the rotation before");

        apply_action(&mut engine, user_context(), Action::Interface(InterfaceAction::Redo))
            .unwrap_or_else(|error| panic!("{mode}: redo fails: {error}"));

        assert_eq!(shown_value(&mut engine, path), set, "{mode}: redo restores the numbers set");

        undo_and_redo(&mut engine);

        assert_eq!(shown_value(&mut engine, path), set, "{mode}: a second redo restores them too");
    }
}

const FREESTYLE_CONTROL_MODE: &str = "scene.view_layer.freestyle_settings.mode";
const SCRIPT_CHOICE: &str = "SCRIPT";
const SCRIPT_ARRIVAL: &str = "#157";

#[test]
fn a_choice_the_setter_refuses_is_offered_as_arriving() {
    let mut engine = startup_engine();
    let live = live_property_of(&*engine.published_snapshot(), FREESTYLE_CONTROL_MODE);
    let Some(PropertyControl::Choice { options, .. }) = live.control else {
        panic!("the control mode row is not a choice row");
    };

    let script = options.iter().find(|option| option.identifier == SCRIPT_CHOICE).expect("SCRIPT is offered");

    assert_eq!(script.arrives.as_deref(), Some(SCRIPT_ARRIVAL));
    assert!(
        options.iter().filter(|option| option.identifier != SCRIPT_CHOICE).all(|option| option.arrives.is_none()),
        "only the refused choice is marked"
    );
}
