use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::started_engine_host;
use melyth_hosting::ffi_editor_snapshots::melyth_image_editor_snapshot::{
    image_editor_snapshot, image_editor_tool_patch,
};
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::image_editor::image_editor_snapshot::SnapshotRequest;
use melyth_interface::node_editor::melyth_node_editor_snapshot::{
    NodeSnapshotPieces, node_editor_snapshot, node_editor_snapshot_patch,
};
use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;
use melyth_interface::text_editors::melyth_text_editors_snapshot::{
    shown_text_of_editor, shown_text_reads_of, text_editor_snapshot,
};
use melyth_interface::view_state::node_editor_place::NodeEditorPlace;

#[test]
fn a_node_patch_over_an_unchanged_project_equals_the_whole_snapshot() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let engine = melyth.engine.published_snapshot();
    let place = NodeEditorPlace { kind: NodeEditorKind::Shader, ..NodeEditorPlace::default() };
    let whole = node_editor_snapshot(&*engine, &place);

    for (header, context) in [(false, false), (true, false), (false, true), (true, true)] {
        let patched = node_editor_snapshot_patch(&*engine, &place, &whole, NodeSnapshotPieces { header, context });

        assert_eq!(patched.as_ref(), Some(&whole), "header patched: {header}, context patched: {context}");
    }
}

#[test]
fn a_node_patch_refuses_a_snapshot_of_another_editor_kind() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let engine = melyth.engine.published_snapshot();
    let shader = NodeEditorPlace { kind: NodeEditorKind::Shader, ..NodeEditorPlace::default() };
    let compositor = NodeEditorPlace { kind: NodeEditorKind::Compositor, ..NodeEditorPlace::default() };
    let held = node_editor_snapshot(&*engine, &shader);

    assert!(node_editor_snapshot_patch(&*engine, &compositor, &held, NodeSnapshotPieces::default()).is_none());
}

#[test]
fn an_image_tool_patch_over_an_unchanged_project_equals_the_whole_snapshot() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let engine = melyth.engine.published_snapshot();
    let request = SnapshotRequest::default();
    let whole = image_editor_snapshot(&*engine, "area", request);
    let patched = image_editor_tool_patch(&*engine, &whole, request);

    assert_eq!(patched.as_ref(), Some(&whole));
}

#[test]
fn an_image_tool_patch_refuses_a_snapshot_answered_for_another_request() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let engine = melyth.engine.published_snapshot();
    let whole = image_editor_snapshot(&*engine, "area", SnapshotRequest::default());
    let asked = SnapshotRequest { in_paint_mode: true, ..SnapshotRequest::default() };

    assert!(image_editor_tool_patch(&*engine, &whole, asked).is_none());
}

#[test]
fn the_text_pieces_a_patch_replaces_are_the_ones_the_whole_snapshot_holds() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let engine = melyth.engine.published_snapshot();
    let whole = text_editor_snapshot(&*engine, true, false);

    assert_eq!(whole.text, shown_text_of_editor(&*engine));
    assert_eq!(whole.reads, shown_text_reads_of(&*engine));
}
