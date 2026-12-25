use melyth_application::engine_connection::connect_application_engine;
use melyth_document_tools::model::project_assembly::ProjectAssembly;
use melyth_document_tools::modifier_stack::ModifierRules;
use std::collections::BTreeSet;

use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::modifier_stack::Modifier;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_actions::interface::InterfaceAction;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;

use crate::graph_rows::{ENGINE_LAYER, GraphRows};

const OBJECTS: usize = 64;
const SUBDIVISION_LEVELS: i64 = 1;
pub const EVALUATION_NODE: &str = "evaluation:solved-meshes";

fn subdivided_scene() -> (Engine, Vec<PartId>) {
    let mut project = ProjectAssembly::startup();
    let cube = project.parts().iter().find(|part| part.kind.is_mesh()).cloned().expect("the startup cube");
    let mut subdivision = Modifier::new("SUBSURF", |_| false).expect("a subdivision modifier");

    subdivision.settings.write("levels", &PropertyValue::Int(SUBDIVISION_LEVELS));
    project.parts_mut().retain(|part| !part.kind.is_mesh());

    let mut objects = Vec::with_capacity(OBJECTS);

    for index in 0..OBJECTS {
        let id = PartId(project.alloc_id());
        let mut placed = cube.clone();

        placed.id = id;
        placed.name = format!("Cube {index}");
        placed.transform.translation_metres = [(index % 8) as f32 * 3.0, 0.0, (index / 8) as f32 * 3.0];
        placed.modifiers = vec![subdivision.clone()];
        project.parts_mut().push(placed);
        objects.push(id);
    }

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let engine = Engine::built_from(project.finish());

    (engine, objects)
}

fn parts_visited(engine: &Engine) -> u64 {
    let counters = engine.evaluated.solved.counters;

    counters.hits + counters.misses
}

pub fn add_evaluation(rows: &mut GraphRows) {
    let (mut engine, objects) = subdivided_scene();
    let moved = objects[OBJECTS / 2];

    engine.refresh_solved_meshes();
    engine
        .execute(Command::SetSelection { selected: vec![moved], active: Some(moved) }, Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));
    engine.refresh_solved_meshes();
    engine.history.published.take();

    let visited_before = parts_visited(&engine);
    let performed = apply_action(
        &mut engine,
        ActionContext { window: None, source: Source::User },
        Action::Interface(InterfaceAction::Translate {
            value_metres: [0.01, 0.0, 0.0],
            orient: Default::default(),
            constraint_axis: [true, false, false],
            editing: Default::default(),
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"));

    engine.refresh_solved_meshes();

    let visited = parts_visited(&engine) - visited_before;
    let changed: BTreeSet<u64> = performed.changed().iter().map(|key| key.key.owner_id).collect();
    let total = engine.document.project.parts().iter().count();
    let caller_waits = engine.evaluated.solved.stack_work.caller_waits();

    rows.add_edge(
        ENGINE_LAYER,
        EVALUATION_NODE,
        "visits-after-one-move",
        format!("parts:{visited}-of-{total}-for-{}-changed", changed.len()),
    );

    if caller_waits > 0 {
        rows.add_edge(ENGINE_LAYER, "job:modifier-stack", "waited-on-by", "thread:main");
        rows.add_edge(ENGINE_LAYER, "thread:main", "waits", format!("count:{caller_waits}"));
    }
}
