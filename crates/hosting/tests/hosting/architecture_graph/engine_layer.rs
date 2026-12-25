use melyth_application::engine_connection::connect_application_engine;
use std::collections::BTreeSet;
use std::time::Instant;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_wire::action_catalogue::action_catalogue;
use melyth_action_wire::action_parsing::{MethodCall, call_from_method};
use melyth_action_wire::schema_examples::example_arguments;
use melyth_application::action_composition::apply_action;
use melyth_application::operation_table::{perform_operation, performs, performs_from_values_alone};
use melyth_document_tools::history::execute::Source;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;

use crate::graph_rows::{ENGINE_LAYER, GraphRows, key_node};

#[derive(Clone, Copy)]
enum StartingState {
    Startup,
    MeshInEditMode,
}

const STARTING_STATES: [StartingState; 2] = [StartingState::Startup, StartingState::MeshInEditMode];
const INTERACTION_BUDGET_MILLISECONDS: f64 = 1.0;
const OVER_INTERACTION_BUDGET_EDGE: &str = "over-interaction-budget";

fn user() -> ActionContext<'static> {
    ActionContext { window: None, source: Source::User }
}

fn engine_in(state: StartingState) -> Engine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();

    if let StartingState::MeshInEditMode = state {
        let meshes: Vec<_> =
            engine.document.project.parts().iter().filter(|part| part.kind.is_mesh()).map(|part| part.id).collect();

        engine
            .execute(Command::SetEditMode { parts: meshes }, Source::User, None)
            .unwrap_or_else(|error| panic!("{error}"));
    }

    engine.refresh_solved_meshes();
    engine.history.published.take();

    engine
}

pub fn add_operations(rows: &mut GraphRows) -> BTreeSet<DataKey> {
    let mut published_anywhere = BTreeSet::new();

    for described in action_catalogue() {
        let hints = &described.hints;

        let operation_node = format!("operation:{}", described.name);

        if described.user_only || described.answered_by_app || hints.open_world || hints.runs_as_job {
            rows.add_edge(ENGINE_LAYER, operation_node.as_str(), "not-sampled", "kind:excluded-from-the-sample");
            continue;
        }

        let operation_started = Instant::now();
        let example = example_arguments(&described.parameters());
        let mut sampled = false;
        let mut reason = "state:changed-nothing-from-any-starting-state";

        for state in STARTING_STATES {
            let Ok(MethodCall::Act(action)) = call_from_method(&described.name, &example) else {
                reason = "example:did-not-parse";
                break;
            };

            let mut engine = engine_in(state);
            let revision = engine.document.project.revision();
            let undo_steps = engine.history.undo_history.pushed;
            let at = Instant::now();
            let applied = apply_action(&mut engine, user(), action);
            let action_milliseconds = at.elapsed().as_secs_f64() * 1000.0;
            let Ok(performed) = applied else {
                reason = "apply:refused-from-every-starting-state";
                continue;
            };

            if engine.document.project.revision() == revision {
                continue;
            }

            sampled = true;

            let at = Instant::now();

            engine.refresh_solved_meshes();

            let evaluation_milliseconds = at.elapsed().as_secs_f64() * 1000.0;

            if action_milliseconds >= INTERACTION_BUDGET_MILLISECONDS {
                rows.add_edge(ENGINE_LAYER, operation_node.as_str(), OVER_INTERACTION_BUDGET_EDGE, "phase:action");
            }
            if evaluation_milliseconds >= INTERACTION_BUDGET_MILLISECONDS {
                rows.add_edge(ENGINE_LAYER, operation_node.as_str(), OVER_INTERACTION_BUDGET_EDGE, "phase:evaluation");
            }

            println!(
                "INTERACTION\t{}\taction {:.3} ms\tevaluation {:.3} ms",
                described.name, action_milliseconds, evaluation_milliseconds
            );

            let published = engine.history.published.take();

            rows.add_edge(ENGINE_LAYER, operation_node.as_str(), "changes", "project");

            for key in &published {
                rows.add_edge(ENGINE_LAYER, operation_node.as_str(), "publishes", key_node(*key));
                published_anywhere.insert(key.key);
            }

            for key in performed.changed() {
                rows.add_edge(ENGINE_LAYER, operation_node.as_str(), "reports", key_node(*key));
            }

            if engine.history.undo_history.pushed != undo_steps {
                let commands = engine.history.undo_history.undo.last().map(|step| &step.inverse);

                for command in commands.into_iter().flat_map(command_kinds_of) {
                    rows.add_edge(
                        ENGINE_LAYER,
                        operation_node.as_str(),
                        "commits-inverse",
                        format!("command:{command}"),
                    );
                }
            }

            break;
        }

        if !sampled {
            rows.add_edge(ENGINE_LAYER, operation_node.as_str(), "not-sampled", reason);
        }

        println!(
            "OPERATION\t{}\t{:.3} ms\t{}",
            described.name,
            operation_started.elapsed().as_secs_f64() * 1000.0,
            if sampled { "sampled" } else { reason }
        );
    }

    published_anywhere
}

pub fn add_operators(rows: &mut GraphRows) -> BTreeSet<DataKey> {
    let mut published_anywhere = BTreeSet::new();

    for operator in OperatorId::all() {
        let operator_node = format!("operator:{}", operator.idname());

        if !performs(operator) {
            rows.add_edge(ENGINE_LAYER, operator_node.as_str(), "performed-by", "nothing");
            continue;
        }

        if !performs_from_values_alone(operator) {
            rows.add_edge(ENGINE_LAYER, operator_node.as_str(), "performed-by", "operation-table:needs-context");
            continue;
        }

        rows.add_edge(ENGINE_LAYER, operator_node.as_str(), "performed-by", "operation-table");

        for state in STARTING_STATES {
            let mut engine = engine_in(state);
            let revision = engine.document.project.revision();
            let undo_steps = engine.history.undo_history.pushed;
            let Some(Ok(_)) = perform_operation(&mut engine, user(), operator, None, &[]) else { continue };

            if engine.document.project.revision() == revision {
                continue;
            }

            for key in &engine.history.published.take() {
                rows.add_edge(ENGINE_LAYER, operator_node.as_str(), "publishes", key_node(*key));
                published_anywhere.insert(key.key);
            }

            if engine.history.undo_history.pushed != undo_steps {
                let commands = engine.history.undo_history.undo.last().map(|step| &step.inverse);

                for command in commands.into_iter().flat_map(command_kinds_of) {
                    rows.add_edge(
                        ENGINE_LAYER,
                        operator_node.as_str(),
                        "commits-inverse",
                        format!("command:{command}"),
                    );
                }
            }

            break;
        }
    }

    published_anywhere
}

fn command_kinds_of(command: &Command) -> Vec<String> {
    if let Command::Batch { commands } = command {
        return commands.iter().flat_map(command_kinds_of).collect();
    }

    let described = format!("{command:?}");
    let kind_end = described.find(|letter: char| !letter.is_alphanumeric()).unwrap_or(described.len());

    vec![described[..kind_end].to_owned()]
}
