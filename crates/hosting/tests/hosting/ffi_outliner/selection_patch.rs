use melyth_application::engine_connection::connect_application_engine;
use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_action_values::document::command::kinds::Command;
use melyth_document_tools::history::execute::Source;
use melyth_hosting::ffi_outliner::melyth_outliner_snapshot::{outliner_snapshot_in_view, outliner_snapshot_patch};
use melyth_interface::outliner::outliner_view_state::OutlinerViewState;
use melyth_operators::select_core::engine::engine_core::Engine;

#[test]
fn a_selection_change_patches_the_rows_to_what_a_full_rebuild_shows() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let state = OutlinerViewState::default();
    let before = outliner_snapshot_in_view(&*engine.published_snapshot(), &state, "outliner");
    let camera = engine
        .document
        .project
        .parts()
        .iter()
        .find(|part| part.name == "Camera")
        .map(|part| part.id)
        .unwrap_or_else(|| panic!("the startup scene has a camera"));

    engine
        .execute(Command::SetSelection { selected: vec![camera], active: Some(camera) }, Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));

    let published = engine.published_snapshot();
    let changed = [
        FieldKey::whole(DataKey::of(camera.0, DataField::Selection)),
        FieldKey::whole(DataKey::of(camera.0, DataField::Active)),
    ];
    let patched = outliner_snapshot_patch(&*published, &state, "outliner", &before, &changed)
        .unwrap_or_else(|| panic!("a selection change is patched"));
    let rebuilt = outliner_snapshot_in_view(&*published, &state, "outliner");

    assert_ne!(before.rows, rebuilt.rows, "the selection moved to the camera");
    assert_eq!(patched, rebuilt, "the patch shows what a full rebuild shows");

    let renamed = [FieldKey::whole(DataKey::of(camera.0, DataField::Name))];

    assert!(outliner_snapshot_patch(&*published, &state, "outliner", &before, &renamed).is_none());
    assert!(outliner_snapshot_patch(&*published, &state, "outliner", &before, &[]).is_none());
}
