use melyth_actions::press_plan::PressPlan;
use melyth_actions::operator_ids::Action;
use melyth_actions::actions_text::console_action::ConsoleAction;
use melyth_actions::actions_text::text_action::TextAction;
use melyth_actions::actions_text::text_editor_settings::TextEditorSettingsChange;

use crate::text_editors::melyth_text_editors_snapshot::{TextEditorsCommandOutcome, page_lines_of, text_action_of};
use crate::text_editors::text_editors_operators::ConsoleOperator;
use crate::text_editors::text_operator_ids::TextOperator;

pub enum TextPress {
    Outcome(TextEditorsCommandOutcome),
    CopySelection(PressPlan),
    Edit { page_lines: Option<PressPlan>, edit: Option<PressPlan> },
}

pub enum ConsolePress {
    Outcome(TextEditorsCommandOutcome),
    Execute { insert: Option<PressPlan>, execute: PressPlan },
}

fn page_lines_plan(operator: &TextOperator) -> Option<PressPlan> {
    let TextOperator::Move { step, .. } = operator else { return None };

    let page_lines = page_lines_of(*step)?;
    let settings = TextEditorSettingsChange { page_lines: Some(page_lines), ..TextEditorSettingsChange::default() };

    Some(PressPlan::of_action(Action::Text(TextAction::EditorSet { settings })))
}

pub fn text_operator_press(operator: TextOperator) -> TextPress {
    match operator {
        TextOperator::Open => return TextPress::Outcome(TextEditorsCommandOutcome::FileRequested),
        TextOperator::Paste { text: None } => return TextPress::Outcome(TextEditorsCommandOutcome::PasteRequested),
        TextOperator::Copy => return TextPress::CopySelection(PressPlan::of_action(Action::Text(TextAction::Copy))),
        _ => {}
    }

    let page_lines = page_lines_plan(&operator);
    let edit = text_action_of(operator).map(|action| PressPlan::of_action(Action::Text(action)));

    TextPress::Edit { page_lines, edit }
}

pub fn console_operator_press(operator: ConsoleOperator) -> ConsolePress {
    match operator {
        ConsoleOperator::Copy { text } => ConsolePress::Outcome(TextEditorsCommandOutcome::Copied(text)),
        ConsoleOperator::Paste => ConsolePress::Outcome(TextEditorsCommandOutcome::PasteRequested),
        ConsoleOperator::Execute { line } => ConsolePress::Execute {
            insert: (!line.is_empty())
                .then(|| PressPlan::of_action(Action::Console(ConsoleAction::Insert { text: line.clone() }))),
            execute: PressPlan::of_action(Action::Console(ConsoleAction::Execute { interactive: Some(true) })),
        },
    }
}
