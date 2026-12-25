use melyth_action_values::rigging::mesh_marker_operations::ShapeKeyOperation;
use melyth_action_values::rigging::shape_keys::ShapeKeys;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_actions::object::object_data_actions::object_data_action::ObjectDataAction;
use melyth_actions::operator_ids::Action;
use melyth_application::action_composition::apply_action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::region::property_press::property_action_of;
use melyth_interface::region::shape_key_rows::shape_key_owner_roots;
use melyth_operators::select_core::engine::engine_core::Engine;

use crate::traced_property_edits::{shown_value, startup_engine, user_context};

fn perform(engine: &mut Engine, action: Action) {
    apply_action(engine, user_context(), action).unwrap_or_else(|error| panic!("{}: {error}", error.kind()));
}

fn active_keys(engine: &mut Engine) -> ShapeKeys {
    let snapshot = engine.published_snapshot();
    let part = snapshot.active_part().unwrap_or_else(|| panic!("an active object"));

    snapshot.part_shape_keys(part).map(|(_, keys)| keys.clone()).unwrap_or_else(|| panic!("shape keys"))
}

fn add_two_keys(engine: &mut Engine) {
    let part = engine.published_snapshot().active_part().unwrap_or_else(|| panic!("an active object"));
    let owner = engine.document.project.shape_key_owner_of(part).unwrap_or_else(|| panic!("it takes shape keys"));

    for _ in 0..2 {
        let operation = ShapeKeyOperation::Add { from_mix: false };

        perform(engine, Action::ObjectData(ObjectDataAction::EditShapeKeys { owner, operation }));
    }

    perform(
        engine,
        Action::ObjectData(ObjectDataAction::EditShapeKeys {
            owner,
            operation: ShapeKeyOperation::SetActive { index: 1 },
        }),
    );
}

fn root_of(engine: &mut Engine, owner: &str) -> String {
    let snapshot = engine.published_snapshot();
    let part = snapshot.active_part().unwrap_or_else(|| panic!("an active object"));

    shape_key_owner_roots(&*snapshot, part)
        .into_iter()
        .find(|(name, _)| *name == owner)
        .map(|(_, root)| root)
        .unwrap_or_else(|| panic!("`{owner}` has a root"))
}

fn edit_row(engine: &mut Engine, path: &str, edited: ShownValue) {
    drag_row(engine, path, edited, None);
}

fn drag_row(engine: &mut Engine, path: &str, edited: ShownValue, gesture: Option<u64>) {
    let action = property_action_of(&*engine.published_snapshot(), path, &edited, gesture)
        .unwrap_or_else(|| panic!("`{path}` builds no action from {edited:?}"));

    perform(engine, action);
}

fn check_rows_reach_the_active_key(engine: &mut Engine) {
    let key_root = root_of(engine, "ShapeKey");
    let owner_root = root_of(engine, "Key");
    let highest = format!("{key_root}.slider_max");
    let relative = format!("{owner_root}.use_relative");

    assert_eq!(shown_value(engine, &highest), ShownValue::Real(1.0));

    edit_row(engine, &highest, ShownValue::Real(4.0));

    assert_eq!(shown_value(engine, &highest), ShownValue::Real(4.0));
    assert_eq!(active_keys(engine).keys[1].slider_max, 4.0);

    perform(engine, Action::Interface(InterfaceAction::Undo));

    assert_eq!(shown_value(engine, &highest), ShownValue::Real(1.0));

    edit_row(engine, &relative, ShownValue::Flag(false));

    assert!(!active_keys(engine).relative);
}

#[test]
fn a_mesh_shape_key_row_shows_and_edits_the_active_key_in_one_undo_step() {
    let mut engine = startup_engine();

    assert_eq!(shown_value(&mut engine, "objects[\"Cube\"].active_shape_key"), ShownValue::Text(String::new()));

    add_two_keys(&mut engine);
    check_rows_reach_the_active_key(&mut engine);

    assert_eq!(shown_value(&mut engine, "objects[\"Cube\"].active_shape_key_index"), ShownValue::Whole(1));
    assert_eq!(shown_value(&mut engine, "objects[\"Cube\"].mode"), ShownValue::Choice("OBJECT".to_owned()));
}

#[test]
fn a_lattice_has_the_same_shape_key_rows_as_a_mesh() {
    let mut engine = startup_engine();

    perform(
        &mut engine,
        Action::ObjectAdd(ObjectAddAction::AddLattice {
            name: Default::default(),
            radius_metres: Default::default(),
            align: Default::default(),
            location_metres: Default::default(),
            reference_euler_radians: Default::default(),
        }),
    );
    add_two_keys(&mut engine);
    check_rows_reach_the_active_key(&mut engine);
}

#[test]
fn dragging_a_shape_key_value_is_one_undo_step() {
    let mut engine = startup_engine();

    add_two_keys(&mut engine);

    let strength = format!("{}.value", root_of(&mut engine, "ShapeKey"));
    let before = shown_value(&mut engine, &strength);

    for dragged in [0.25, 0.5, 0.75] {
        drag_row(&mut engine, &strength, ShownValue::Real(dragged), Some(77));
    }

    assert_eq!(shown_value(&mut engine, &strength), ShownValue::Real(0.75));

    perform(&mut engine, Action::Interface(InterfaceAction::Undo));

    assert_eq!(shown_value(&mut engine, &strength), before);
}
