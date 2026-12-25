use crate::text_editors::console_snapshot::ConsoleLineKind;
use crate::text_editors::info_snapshot::{InfoRow, InfoRowKind, InfoSnapshot};
use crate::text_editors::text_editor_snapshot::{ShownText, TextEditorSnapshot, TextSpot};
use crate::text_editors::text_editors_operators::{InfoOperator, InfoSelectAll};
use crate::text_editors::text_operator_ids::TextOperator;
use crate::text_editors::text_operator_ids::{TextDeleteStep, TextMoveStep};
use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::document::text_buffer_block::TextBlock;
use melyth_action_values::document::text_buffer_block::TextPosition;
use melyth_action_values::modeling::text_buffer_editing::DeleteKind;
use melyth_action_values::scrollback_line::ScrollbackKind;
use melyth_action_values::text_buffer::line_edit_kinds::LineMoveDirection;
use melyth_action_values::text_buffer::text_cursor::CursorMove;
use melyth_actions::actions_text::text_action::TextAction;
use melyth_actions::actions_text::text_editor_settings::TextEditorSettingsChange;
use melyth_actions::operator_ids::Action;
use melyth_actions::press_plan::PressPlan;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::session_interface_core::info_log::{InfoLog, InfoReportKind, ReportRangeMode, ReportSelectAll};
use melyth_operators::session_interface_core::info_log_requests::{
    InfoLogReply, InfoLogRequest, answer_info_log_request,
};
use melyth_scripting_core::script_runner_core_scripting_state::python_driver::PythonDriverStatus;
use melyth_scripting_core::text_format_core_python_formatting::syntax_language::{
    SyntaxLanguage, language_of_text_name,
};
use std::hash::{DefaultHasher, Hash, Hasher};

pub const INFO_EMPTY_MESSAGE: &str = "Each operation you run, and each problem, is listed here.";

#[derive(Clone, Debug, PartialEq)]
pub enum TextEditorsCommandOutcome {
    Applied(bool),
    Copied(String),
    PasteRequested,
    FileRequested,
}

pub enum InfoCommandOutcome {
    Updated(InfoLog),
    Copied(String),
}

pub fn missing_python_reason(python: &PythonDriverStatus) -> Option<String> {
    match python {
        PythonDriverStatus::Missing { reason } => Some(reason.clone()),
        PythonDriverStatus::Found { .. } | PythonDriverStatus::Unchecked => None,
    }
}

pub fn body_revision_of(body: &str) -> u64 {
    let mut hasher = DefaultHasher::new();

    body.hash(&mut hasher);

    hasher.finish()
}

pub fn spot_of(position: TextPosition) -> TextSpot {
    TextSpot::new(position.line, position.column_bytes)
}

pub fn shown_text_of(text: &TextBlock) -> ShownText {
    let body = text.contents();

    ShownText {
        name: text.name.clone(),
        revision: body_revision_of(&body),
        file_path: text.filepath.clone(),
        is_python: language_of_text_name(&text.name) == SyntaxLanguage::Python,
        caret: spot_of(text.caret),
        anchor: spot_of(text.anchor),
        body,
    }
}

pub fn shown_text_of_editor(engine: &EngineSnapshot) -> Option<ShownText> {
    let id = engine.services().text_editor.text?;

    engine.project().texts().by_id(id).map(shown_text_of)
}

pub fn shown_text_reads_of(engine: &EngineSnapshot) -> Vec<DataKey> {
    engine
        .services()
        .text_editor
        .text
        .map(|id| vec![DataKey::of(id.0, DataField::Contents), DataKey::of(id.0, DataField::Name)])
        .unwrap_or_default()
}

pub fn text_editor_snapshot(engine: &EngineSnapshot, shows_footer: bool, shows_sidebar: bool) -> TextEditorSnapshot {
    let needs_python = missing_python_reason(&engine.services().scripting.python);

    TextEditorSnapshot {
        text: shown_text_of_editor(engine),
        texts: engine.project().texts().iter().map(|text| text.name.clone()).collect(),
        runs_scripts: needs_python.is_none(),
        needs_python,
        shows_footer,
        shows_sidebar,
        reads: shown_text_reads_of(engine),
    }
}

pub fn console_line_kind_of(kind: ScrollbackKind) -> ConsoleLineKind {
    match kind {
        ScrollbackKind::Output => ConsoleLineKind::Output,
        ScrollbackKind::Input => ConsoleLineKind::Input,
        ScrollbackKind::Info => ConsoleLineKind::Info,
        ScrollbackKind::Error => ConsoleLineKind::Error,
    }
}

pub fn info_row_kind_of(kind: InfoReportKind) -> InfoRowKind {
    match kind {
        InfoReportKind::Operation => InfoRowKind::Operation,
        InfoReportKind::Info => InfoRowKind::Info,
        InfoReportKind::Warning => InfoRowKind::Warning,
        InfoReportKind::Error => InfoRowKind::Error,
    }
}

pub fn info_snapshot(info_log: &InfoLog) -> InfoSnapshot {
    let selected = info_log.selected();

    InfoSnapshot {
        reports: info_log
            .reports()
            .iter()
            .map(|report| InfoRow {
                id: report.id,
                kind: info_row_kind_of(report.kind),
                text: report.text.clone(),
                selected: selected.contains(&report.id),
            })
            .collect(),
        empty_message: INFO_EMPTY_MESSAGE.to_owned(),
    }
}

pub fn report_select_all_of(select_all: InfoSelectAll) -> ReportSelectAll {
    match select_all {
        InfoSelectAll::Select => ReportSelectAll::Select,
        InfoSelectAll::Deselect => ReportSelectAll::Deselect,
        InfoSelectAll::Invert => ReportSelectAll::Invert,
        InfoSelectAll::Toggle => ReportSelectAll::Toggle,
    }
}

pub fn info_log_request_of(info_log: &InfoLog, operator: InfoOperator) -> Option<InfoLogRequest> {
    let info_log = info_log.clone();

    match operator {
        InfoOperator::Pick { id, extend } => Some(InfoLogRequest::InfoLogPick { info_log, id: Some(id), extend }),
        InfoOperator::SelectRange { start, end, adds } => Some(InfoLogRequest::InfoLogSelectRange {
            info_log,
            start,
            end,
            mode: if adds { ReportRangeMode::Add } else { ReportRangeMode::Set },
        }),
        InfoOperator::SelectAll(select_all) => {
            Some(InfoLogRequest::InfoLogSelectAll { info_log, action: report_select_all_of(select_all) })
        }
        InfoOperator::Delete => Some(InfoLogRequest::InfoLogDeleteSelected { info_log }),
        InfoOperator::Copy => Some(InfoLogRequest::InfoLogSelectedText { info_log }),
        InfoOperator::SelectBox => None,
    }
}

pub fn apply_info_operator(info_log: &InfoLog, operator: InfoOperator) -> Option<InfoCommandOutcome> {
    let request = info_log_request_of(info_log, operator)?;

    match answer_info_log_request(request) {
        InfoLogReply::InfoLogPick { updated }
        | InfoLogReply::InfoLogSelectRange { updated }
        | InfoLogReply::InfoLogSelectAll { updated }
        | InfoLogReply::InfoLogDeleteSelected { updated } => Some(InfoCommandOutcome::Updated(updated)),
        InfoLogReply::InfoLogSelectedText(text) => Some(InfoCommandOutcome::Copied(text)),
        _ => None,
    }
}

pub fn delete_kind_of(step: TextDeleteStep) -> DeleteKind {
    match step {
        TextDeleteStep::NextCharacter => DeleteKind::NextCharacter,
        TextDeleteStep::PreviousCharacter => DeleteKind::PreviousCharacter,
        TextDeleteStep::NextWord => DeleteKind::NextWord,
        TextDeleteStep::PreviousWord => DeleteKind::PreviousWord,
    }
}

pub fn cursor_move_of(step: TextMoveStep) -> CursorMove {
    match step {
        TextMoveStep::LineBegin => CursorMove::LineBegin,
        TextMoveStep::LineEnd => CursorMove::LineEnd,
        TextMoveStep::FileTop => CursorMove::FileTop,
        TextMoveStep::FileBottom => CursorMove::FileBottom,
        TextMoveStep::PreviousCharacter => CursorMove::PreviousCharacter,
        TextMoveStep::NextCharacter => CursorMove::NextCharacter,
        TextMoveStep::PreviousWord => CursorMove::PreviousWord,
        TextMoveStep::NextWord => CursorMove::NextWord,
        TextMoveStep::PreviousLine => CursorMove::PreviousLine,
        TextMoveStep::NextLine => CursorMove::NextLine,
        TextMoveStep::PreviousPage { .. } => CursorMove::PreviousPage,
        TextMoveStep::NextPage { .. } => CursorMove::NextPage,
    }
}

pub fn page_lines_of(step: TextMoveStep) -> Option<usize> {
    match step {
        TextMoveStep::PreviousPage { lines } | TextMoveStep::NextPage { lines } => Some(lines),
        _ => None,
    }
}

pub fn moved_text_action(step: TextMoveStep, extends_selection: bool) -> TextAction {
    let move_type = Some(cursor_move_of(step));

    if extends_selection { TextAction::MoveSelect { move_type } } else { TextAction::Move { move_type } }
}

pub fn text_action_of(operator: TextOperator) -> Option<TextAction> {
    let action = match operator {
        TextOperator::Open | TextOperator::Copy | TextOperator::Paste { text: None } | TextOperator::Browse => {
            return None;
        }
        TextOperator::Show { name } => TextAction::EditorSet {
            settings: TextEditorSettingsChange { text: Some(name), ..TextEditorSettingsChange::default() },
        },
        TextOperator::New => TextAction::New { name: None },
        TextOperator::Reload => TextAction::Reload,
        TextOperator::Save => TextAction::Save,
        TextOperator::MakeInternal => TextAction::MakeInternal,
        TextOperator::RunScript => TextAction::RunScript,
        TextOperator::UpdateShader => TextAction::UpdateShader,
        TextOperator::Insert { text } => TextAction::Insert { text },
        TextOperator::Delete { step } => TextAction::Delete { delete_type: Some(delete_kind_of(step)) },
        TextOperator::LineBreak => TextAction::LineBreak,
        TextOperator::Indent => TextAction::Indent,
        TextOperator::Unindent => TextAction::Unindent,
        TextOperator::IndentOrAutocomplete => TextAction::IndentOrAutocomplete,
        TextOperator::CommentToggle => TextAction::CommentToggle { comment_type: None },
        TextOperator::DuplicateLine => TextAction::DuplicateLine,
        TextOperator::MoveLines { upwards } => TextAction::MoveLines {
            direction: Some(if upwards { LineMoveDirection::Up } else { LineMoveDirection::Down }),
        },
        TextOperator::Cut => TextAction::Cut,
        TextOperator::Paste { text } => TextAction::Paste { text, selection: None },
        TextOperator::Move { step, extends_selection } => moved_text_action(step, extends_selection),
        TextOperator::CursorSet { line, column_bytes } => TextAction::CursorSet { line, column_bytes },
        TextOperator::SelectionSet { line, column_bytes } => TextAction::SelectionSet { line, column_bytes },
        TextOperator::Jump { line } => TextAction::Jump { line },
        TextOperator::SelectAll => TextAction::SelectAll,
        TextOperator::SelectLine => TextAction::SelectLine,
        TextOperator::SelectWord => TextAction::SelectWord,
        TextOperator::LineNumber { typed } => TextAction::LineNumber { typed },
        TextOperator::OverwriteToggle => TextAction::OverwriteToggle,
        TextOperator::StartFind => TextAction::StartFind,
        TextOperator::Find => TextAction::Find,
        TextOperator::FindSetSelected => TextAction::FindSetSelected,
        TextOperator::Replace { every_match } => TextAction::Replace { all: Some(every_match) },
        TextOperator::ReplaceSetSelected => TextAction::ReplaceSetSelected,
        TextOperator::Autocomplete => TextAction::Autocomplete,
        TextOperator::ToObject { one_per_line } => {
            TextAction::ToObject { split_lines: Some(one_per_line), view_rotation: None }
        }
    };

    Some(action)
}

pub fn open_text_file_plan(filepath: String) -> PressPlan {
    PressPlan::of_action(Action::Text(TextAction::Open { filepath, internal: None }))
}
