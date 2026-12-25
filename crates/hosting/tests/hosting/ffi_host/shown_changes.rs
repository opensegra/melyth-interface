use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface::view_state::shown_changes::{ShownChanges, interface_change_key};

const CUBE: u64 = 7;

fn reader_of(read: &[DataKey]) -> impl Fn(FieldKey) -> bool + '_ {
    move |key| read.contains(&key.key)
}

#[test]
fn a_mesh_edit_reaches_its_mesh_reader_and_never_a_name_reader() {
    let mut changes = ShownChanges::default();

    changes.deliver(vec![DataKey::of(CUBE, DataField::Name)]);

    let read_through = Some(changes.latest());

    changes.deliver(vec![DataKey::of(CUBE, DataField::Mesh)]);

    assert!(changes.reaches_reader(read_through, reader_of(&[DataKey::of(CUBE, DataField::Mesh)])));
    assert!(!changes.reaches_reader(read_through, reader_of(&[DataKey::of(CUBE, DataField::Name)])));
    assert!(!changes.reaches_reader(read_through, reader_of(&[])));
}

#[test]
fn a_rename_reaches_its_name_reader_and_an_interface_change_its_own_reader() {
    let mut changes = ShownChanges::default();

    changes.deliver(vec![DataKey::of(CUBE, DataField::Name)]);

    let read_through = Some(changes.latest());

    changes.deliver(vec![DataKey::of(CUBE, DataField::Name)]);

    assert!(changes.reaches_reader(read_through, reader_of(&[DataKey::of(CUBE, DataField::Name)])));
    assert!(!changes.reaches_reader(read_through, reader_of(&[interface_change_key()])));

    let read_through = Some(changes.latest());

    changes.deliver(vec![interface_change_key()]);

    assert!(changes.reaches_reader(read_through, reader_of(&[interface_change_key()])));
    assert!(!changes.reaches_reader(read_through, reader_of(&[DataKey::of(CUBE, DataField::Name)])));
}

#[test]
fn a_reader_that_never_read_and_a_reader_older_than_the_kept_changes_read_again() {
    let mut changes = ShownChanges::default();
    let name_reader = [DataKey::of(CUBE, DataField::Name)];

    assert!(changes.reaches_reader(None, reader_of(&name_reader)));

    changes.deliver(vec![DataKey::of(CUBE, DataField::Mesh); 5_000]);

    assert!(changes.reaches_reader(Some(0), reader_of(&name_reader)));
    assert!(!changes.reaches_reader(Some(changes.latest()), reader_of(&name_reader)));
}

#[test]
fn a_hint_an_undo_step_or_a_workspace_change_misses_a_transform_reader_and_a_move_reaches_it() {
    let mut changes = ShownChanges::default();
    let transform_reader = [DataKey::of(CUBE, DataField::Transform)];

    changes.deliver(vec![DataKey::of(CUBE, DataField::Name)]);

    let read_through = Some(changes.latest());

    changes.deliver(vec![
        DataKey::of(CUBE, DataField::Hints),
        DataKey::of(CUBE, DataField::UndoHistory),
        DataKey::of(CUBE, DataField::Workspaces),
    ]);

    assert!(!changes.reaches_reader(read_through, reader_of(&transform_reader)));
    assert!(changes.reaches_reader(read_through, reader_of(&[DataKey::of(CUBE, DataField::Workspaces)])));

    changes.deliver(vec![DataKey::of(CUBE, DataField::Transform)]);

    assert!(changes.reaches_reader(read_through, reader_of(&transform_reader)));
}

#[test]
fn a_turn_that_delivered_nothing_reaches_no_reader() {
    let mut changes = ShownChanges::default();
    let mesh_reader = [DataKey::of(CUBE, DataField::Mesh)];

    changes.deliver(vec![DataKey::of(CUBE, DataField::Mesh)]);

    let read_through = Some(changes.latest());

    changes.deliver(Vec::<DataKey>::new());

    assert!(!changes.reaches_reader(read_through, reader_of(&mesh_reader)));
}
