#![cfg(test)]

use std::time::{Duration, Instant};

use melyth_foundation::part_workers::prepare_parts_off_thread;
use melyth_engine_library as _;

mod editor_parts;
mod engine_layer;
mod evaluation_layer;
mod graph_rows;
mod hosted_window;
mod interface_layer;
mod key_routes;
mod tree_nodes;

use crate::graph_rows::GraphRows;
use crate::hosted_window::ShownWindow;
use crate::tree_nodes::TreeBuilds;

#[test]
#[ignore = "architecture graph: run by `xtask architecture-graph`, which checks the graph's rules and writes apps/melyth/docs/map"]
fn the_architecture_graph_is_read_from_the_typed_code() {
    prepare_parts_off_thread();

    let mut rows = GraphRows::default();
    let mut builds = TreeBuilds::default();
    let mut phase = Instant::now();
    let mut window = ShownWindow::opened();

    phase = timed_phase("open-window", phase);

    let parts_on_tree = interface_layer::add_window_tree(&mut rows, &window, &mut builds);

    editor_parts::add_editor_parts(&mut rows, &parts_on_tree);
    phase = timed_phase("interface-layer", phase);

    let mut published = engine_layer::add_operations(&mut rows);

    phase = timed_phase("operations", phase);
    published.extend(engine_layer::add_operators(&mut rows));
    phase = timed_phase("operators", phase);

    key_routes::add_key_routes(&mut rows, &published, &mut window, &mut builds);

    let key_routes_elapsed = phase.elapsed();

    phase = timed_phase("key-routes", phase);
    assert!(key_routes_elapsed < Duration::from_secs(15), "routing graph keys took {key_routes_elapsed:?}");
    evaluation_layer::add_evaluation(&mut rows);
    timed_phase("evaluation", phase);

    assert!(!rows.is_empty(), "the graph reads no node from the code");

    rows.print_rows();
}

fn timed_phase(name: &str, started: Instant) -> Instant {
    println!("PHASE\t{name}\t{:.3} s", started.elapsed().as_secs_f64());

    Instant::now()
}
