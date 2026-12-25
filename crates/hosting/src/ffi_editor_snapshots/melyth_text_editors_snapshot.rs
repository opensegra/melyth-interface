use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::text_editors::text_press::{
    ConsolePress, TextPress, console_operator_press, text_operator_press,
};

use melyth_interface::text_editors::console_snapshot::{ConsoleLine, ConsoleLineKind, ConsoleSnapshot};
use melyth_interface::text_editors::melyth_text_editors_snapshot::open_text_file_plan;
use melyth_interface::text_editors::melyth_text_editors_snapshot::{
    TextEditorsCommandOutcome, console_line_kind_of, missing_python_reason,
};
use melyth_interface::text_editors::text_editors_operators::ConsoleOperator;
use melyth_interface::text_editors::text_operator_ids::TextOperator;

use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

pub fn console_snapshot(engine: &EngineSnapshot) -> ConsoleSnapshot {
    let editor = OtherEditor::Console;
    let needs_python = missing_python_reason(&engine.services().scripting.python);
    let mut scrollback: Vec<ConsoleLine> = engine
        .services()
        .console
        .scrollback
        .iter()
        .map(|row| ConsoleLine { kind: console_line_kind_of(row.kind), text: row.text.clone() })
        .collect();

    if scrollback.is_empty() {
        scrollback = vec![
            ConsoleLine { kind: ConsoleLineKind::Output, text: "MELYTH INTERACTIVE CONSOLE".to_owned() },
            ConsoleLine {
                kind: ConsoleLineKind::Output,
                text: "Builtin Modules:       melyth, melyth.data, melyth.ops, melyth.props, melyth.types, melyth.context, melyth.utils"
                    .to_owned(),
            },
            ConsoleLine {
                kind: ConsoleLineKind::Output,
                text: "Convenience Imports:   from mathutils import *; from math import *".to_owned(),
            },
            ConsoleLine {
                kind: ConsoleLineKind::Output,
                text: "Convenience Variables: C = melyth.context, D = melyth.data".to_owned(),
            },
        ];
    }

    ConsoleSnapshot {
        scrollback,
        prompt: engine.services().console.prompt.clone(),
        executes: needs_python.is_none(),
        arrives: editor.arrives().to_owned(),
        needs_python,
    }
}

pub fn open_text_file(melyth: &mut MelythEngine, filepath: String) -> bool {
    let plan = open_text_file_plan(filepath);

    melyth.engine.perform_press_plan(plan)
}

pub fn apply_text_operator(melyth: &mut MelythEngine, operator: TextOperator) -> Option<TextEditorsCommandOutcome> {
    match text_operator_press(operator) {
        TextPress::Outcome(outcome) => Some(outcome),
        TextPress::CopySelection(plan) => {
            if !melyth.engine.perform_press_plan(plan) {
                return Some(TextEditorsCommandOutcome::Applied(false));
            }

            let clipboard = melyth.engine.published_snapshot().services().text_editor.clipboard.clone();

            Some(TextEditorsCommandOutcome::Copied(clipboard))
        }
        TextPress::Edit { page_lines, edit } => {
            if let Some(page_lines) = page_lines {
                melyth.engine.perform_press_plan(page_lines);
            }

            Some(TextEditorsCommandOutcome::Applied(melyth.engine.perform_press_plan(edit?)))
        }
    }
}

pub fn apply_console_operator(
    melyth: &mut MelythEngine,
    operator: ConsoleOperator,
) -> Option<TextEditorsCommandOutcome> {
    let outcome = match console_operator_press(operator) {
        ConsolePress::Outcome(outcome) => outcome,
        ConsolePress::Execute { insert, execute } => {
            let typed = insert.is_some_and(|insert| melyth.engine.perform_press_plan(insert));
            let executed = melyth.engine.perform_press_plan(execute);

            TextEditorsCommandOutcome::Applied(typed || executed)
        }
    };

    Some(outcome)
}
