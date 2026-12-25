use melyth_document_tools::command::command_application::CommandApplicationRules;
use melyth_engine_library as _;
use std::time::Instant;

use melyth_action_values::document::command::kinds::Command;
use melyth_engine_rpc::state_changes::StateChanges;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::session_element_core::engine_state::EngineStateEngine;

fn millis(at: Instant) -> f64 {
    at.elapsed().as_secs_f64() * 1000.0
}

fn least(taken: &[f64]) -> f64 {
    taken.iter().copied().fold(f64::MAX, f64::min)
}

#[test]
fn where_a_refresh_spends_its_time() {
    let mut engine = Engine::startup();
    let mut changes = StateChanges::default();
    let first = changes.since_last(&mut engine).unwrap();

    println!("PROBE first reply {} bytes", first.len());

    let mut built = Vec::new();
    let mut whole = Vec::new();
    let mut quiet = Vec::new();

    for _ in 0..9 {
        let at = Instant::now();
        let snapshot = engine.state();

        built.push(millis(at));
        drop(snapshot);

        changes.forget_sent();

        let at = Instant::now();
        let everything = changes.since_last(&mut engine).unwrap();
        let took = millis(at);

        whole.push(took);

        let at = Instant::now();
        let nothing = changes.since_last(&mut engine).unwrap();

        quiet.push(millis(at));

        assert_eq!(nothing, "{}", "nothing changed, so nothing is sent");
        assert!(everything.len() > 1000, "the whole state is more than a kilobyte");
    }

    println!("PROBE state() {:.3} ms", least(&built));
    println!("PROBE whole state {:.3} ms", least(&whole));
    println!("PROBE nothing changed {:.3} ms", least(&quiet));

    let cube = engine.document.project.parts().last().map(|part| part.id).unwrap();
    let mut selects = Vec::new();

    for round in 0..9 {
        let selected = if round % 2 == 1 { Vec::new() } else { vec![cube] };

        Command::SetSelection { selected, active: Some(cube) }
            .apply(&mut engine.document.project)
            .unwrap_or_else(|error| panic!("{error}"));

        let at = Instant::now();
        let reply = changes.since_last(&mut engine).unwrap();

        selects.push((millis(at), reply.len()));
    }

    let took: Vec<f64> = selects.iter().map(|(took, _)| *took).collect();

    println!("PROBE selection change {:.3} ms, {} bytes", least(&took), selects.last().map_or(0, |(_, size)| *size));
}
