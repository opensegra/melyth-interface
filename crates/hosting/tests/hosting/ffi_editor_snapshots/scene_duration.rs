use melyth_application::engine_connection::connect_application_engine;
use melyth_action_values::document::command::kinds::Command;
use melyth_document_tools::history::execute::Source;
use melyth_foundation::heap_tally::{note_heap_growth, note_heap_shrink};
use melyth_interface::window_bars::melyth_window_bars_snapshot::status_bar_snapshot;
use melyth_operators::select_core::engine::engine_core::Engine;

#[test]
fn the_status_bar_reads_the_scene_s_duration_and_the_frame_it_sits_on() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::new();
    let snapshot = status_bar_snapshot(&*engine.published_snapshot(), Vec::new());

    assert_eq!(
        snapshot.scene_duration.as_deref(),
        Some("Duration: 00:10+10 (Frame 1/250)"),
        "the factory scene runs frames 1 to 250 at 24 frames a second"
    );
}

#[test]
fn the_duration_counts_the_frame_from_the_scene_s_start() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::new();

    let mut timing = engine.document.project.active_scene().expect("the project has an active scene").timing.clone();

    timing.frame_start = 11;
    timing.frame_end = 20;
    timing.frame_current = 15;
    engine
        .execute(Command::SetSceneTiming { timing: Box::new(timing) }, Source::User, None)
        .expect("the timing is set");

    let snapshot = status_bar_snapshot(&*engine.published_snapshot(), Vec::new());

    assert_eq!(snapshot.scene_duration.as_deref(), Some("Duration: 00:00+10 (Frame 5/10)"));
}

#[test]
fn the_duration_sits_between_the_statistics_and_the_memory() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::new();
    let mut snapshot = status_bar_snapshot(&*engine.published_snapshot(), Vec::new());

    snapshot.statistics = Some("Objects:0/3".to_owned());
    snapshot.allocator_in_use_bytes = Some(104_857_600);

    let text = snapshot.info_text();
    let duration = text.find("Duration:").expect("the duration is shown");

    assert!(duration > text.find("Objects:").expect("the statistics are shown"));
    assert!(duration < text.find("Memory:").expect("the memory is shown"));
}

const TALLIED_BLOCK_BYTES: u64 = 64 * 1_048_576;
const CONCURRENT_TEST_NOISE_BYTES: u64 = 16 * 1_048_576;

fn shown_memory_bytes(engine: &mut Engine) -> u64 {
    match status_bar_snapshot(&*engine.published_snapshot(), Vec::new()).allocator_in_use_bytes {
        Some(bytes) => bytes,
        None => panic!("the status bar shows a memory figure"),
    }
}

#[test]
fn the_status_bar_memory_follows_the_engine_allocator_s_tally() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::new();
    let before = shown_memory_bytes(&mut engine);

    note_heap_growth(TALLIED_BLOCK_BYTES as usize);

    let holding = shown_memory_bytes(&mut engine);

    note_heap_shrink(TALLIED_BLOCK_BYTES as usize);

    let released = shown_memory_bytes(&mut engine);

    assert!(
        holding.abs_diff(before + TALLIED_BLOCK_BYTES) <= CONCURRENT_TEST_NOISE_BYTES,
        "the reference prints MEM_get_memory_in_use() after \"Memory:\" at info_stats.cc:792-800, the sum of its own \
         allocator's in-use bytes (mallocn.cc:64, mallocn_lockfree_impl.cc:561-564, memory_usage.cc:242-253), not \
         the OS process footprint: 67108864 tallied bytes must move the figure by ~67108864, from {before} to \
         {holding} (D-7341)"
    );
    assert!(
        released.abs_diff(before) <= CONCURRENT_TEST_NOISE_BYTES,
        "releasing the 67108864 tallied bytes puts the figure back near {before} (got {released}), because the \
         status bar reads the allocator's live tally and nothing else (D-7341)"
    );
}
