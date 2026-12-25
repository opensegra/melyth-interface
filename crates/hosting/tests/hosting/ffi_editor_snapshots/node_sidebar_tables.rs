use crate::hosted_engine::engine_of;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::started_engine_host;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_editor_snapshots::melyth_node_editor_commands::apply_node_editor_property;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::node_editor::melyth_node_editor_outcome::NodeEditorOutcome;
use melyth_interface::node_editor::melyth_node_editor_snapshot::node_editor_snapshot;
use melyth_interface::node_editor::node_area_options::NodeAreaOptions;
use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;
use melyth_interface::node_editor::node_sidebar_tab::SidebarTab;
use melyth_interface::node_editor::sidebar_tables::{COMPOSITOR_DEVICE_PATH, panels_closed_at_first, sidebar_content};
use melyth_interface::view_state::node_editor_place::NodeEditorPlace;

fn compositor_place() -> NodeEditorPlace {
    NodeEditorPlace { kind: NodeEditorKind::Compositor, ..NodeEditorPlace::default() }
}

#[test]
fn the_performance_device_row_reaches_the_scene_in_one_undo_step_and_reads_back() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let place = compositor_place();
    let undo_steps = engine_of(&mut melyth).history.undo_history.pushed;
    let shown = node_editor_snapshot(&*melyth.engine.published_snapshot(), &place);
    let content = sidebar_content(&shown, SidebarTab::Options, &NodeAreaOptions::default(), &panels_closed_at_first());

    assert!(content.values.contains_key(COMPOSITOR_DEVICE_PATH), "the Performance panel shows its Device row");

    let edited = apply_node_editor_property(
        &mut melyth,
        &place,
        COMPOSITOR_DEVICE_PATH,
        &ShownValue::Choice("CPU".to_owned()),
        None,
    );

    assert_eq!(edited, NodeEditorOutcome::Applied(true), "the Device row writes the scene's compositor device");
    assert_eq!(engine_of(&mut melyth).history.undo_history.pushed, undo_steps + 1, "one edit is one undo step");

    let read_back = node_editor_snapshot(&*melyth.engine.published_snapshot(), &place);
    let device = read_back.compositor_settings.as_ref().map(|settings| settings.device.as_str());

    assert_eq!(device, Some("CPU"), "the sidebar reads the written device back");
}
