use melyth_application::engine_connection::connect_application_engine;
use melyth_hosting::ffi_outliner::melyth_outliner_snapshot::outliner_snapshot_in_view;
use melyth_interface::outliner::outliner_view_state::OutlinerViewState;
use melyth_operators::select_core::engine::engine_core::Engine;

#[test]
fn the_view_layer_reserves_the_mode_column_in_object_mode_and_draws_no_toggle() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let snapshot = outliner_snapshot_in_view(&*engine.published_snapshot(), &OutlinerViewState::default(), "outliner");

    assert!(snapshot.columns.shows_mode, "the startup outliner reserves the mode column");
    assert!(snapshot.rows.iter().all(|row| row.editing_mode.is_none()), "no object is in Edit Mode, so no toggle");
}
