use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::data_browsers::spreadsheet_snapshot::SpreadsheetFilterOperation;
use melyth_engine_session::spreadsheet_fetch::SpreadsheetEvaluation;
use melyth_foundation::names::name_words::words_after;

pub const EVALUATION_PATH: &str = "spreadsheet.object_eval_state";
pub const SELECTED_ONLY_PATH: &str = "spreadsheet.show_only_selected";
pub const USE_FILTER_PATH: &str = "spreadsheet.use_filter";
pub const INTERNAL_ATTRIBUTES_PATH: &str = "spreadsheet.show_internal_attributes";
pub const ADD_ROW_FILTER: &str = OperatorId::SPREADSHEET_ADD_ROW_FILTER_RULE.idname();
pub const REMOVE_ROW_FILTER: &str = OperatorId::SPREADSHEET_REMOVE_ROW_FILTER_RULE.idname();
const CHOOSE_DATASET: &str = OperatorId::SPREADSHEET_CHANGE_SPREADSHEET_DATA_SOURCE.idname();
pub const TOGGLE_PIN: &str = OperatorId::SPREADSHEET_TOGGLE_PIN.idname();
const COLUMN_WIDTH: &str = "spreadsheet.column_width";
const COLUMN_MOVE: &str = "spreadsheet.column_move";
const ROW_FILTERS_PREFIX: &str = "spreadsheet.row_filters.";

#[derive(Clone, Debug, PartialEq)]
pub enum SpreadsheetFilterEdit {
    Enabled(bool),
    Expanded(bool),
    Column(String),
    Operation(SpreadsheetFilterOperation),
    Value { component: usize, number: f64 },
    Threshold(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub enum SpreadsheetCommand {
    ChooseDataset { id: String },
    TogglePin,
    SetEvaluation(SpreadsheetEvaluation),
    SetSelectedOnly(bool),
    SetUseFilter(bool),
    SetShowsInternalAttributes(bool),
    AddRowFilter,
    RemoveRowFilter { index: usize },
    EditRowFilter { index: usize, edit: SpreadsheetFilterEdit },
    SetColumnWidth { name: String, width_points: f64 },
    MoveColumn { name: String, target: usize },
}

pub fn dataset_operator_id(id: &str) -> String {
    format!("{CHOOSE_DATASET}:{id}")
}

pub fn remove_filter_operator_id(index: usize) -> String {
    format!("{REMOVE_ROW_FILTER}:{index}")
}

pub fn column_width_operator_id(name: &str, width_points: f64) -> String {
    format!("{COLUMN_WIDTH}:{width_points}:{name}")
}

pub fn column_move_operator_id(name: &str, target: usize) -> String {
    format!("{COLUMN_MOVE}:{target}:{name}")
}

pub fn filter_field_path(index: usize, field: &str) -> String {
    format!("{ROW_FILTERS_PREFIX}{index}.{field}")
}

pub(crate) fn parse_operator(operator_id: &str) -> Option<SpreadsheetCommand> {
    if operator_id == ADD_ROW_FILTER {
        return Some(SpreadsheetCommand::AddRowFilter);
    }
    if operator_id == TOGGLE_PIN {
        return Some(SpreadsheetCommand::TogglePin);
    }

    let (name, argument) = operator_id.split_once(':')?;

    match name {
        CHOOSE_DATASET if !argument.is_empty() => Some(SpreadsheetCommand::ChooseDataset { id: argument.to_owned() }),
        REMOVE_ROW_FILTER => argument.parse().ok().map(|index| SpreadsheetCommand::RemoveRowFilter { index }),
        COLUMN_WIDTH => {
            let (width, column) = argument.split_once(':')?;
            let width_points = width.parse::<f64>().ok().filter(|width| width.is_finite() && *width > 0.0)?;

            (!column.is_empty()).then(|| SpreadsheetCommand::SetColumnWidth { name: column.to_owned(), width_points })
        }
        COLUMN_MOVE => {
            let (target, column) = argument.split_once(':')?;
            let target = target.parse().ok()?;

            (!column.is_empty()).then(|| SpreadsheetCommand::MoveColumn { name: column.to_owned(), target })
        }
        _ => None,
    }
}

fn parse_filter_edit(field: &str, shown: &ShownValue) -> Option<SpreadsheetFilterEdit> {
    let number = match shown {
        ShownValue::Real(number) => Some(*number),
        ShownValue::Whole(number) => Some(*number as f64),
        ShownValue::Flag(flag) => Some(if *flag { 1.0 } else { 0.0 }),
        _ => None,
    };

    match (field, shown) {
        ("enabled", ShownValue::Flag(flag)) => Some(SpreadsheetFilterEdit::Enabled(*flag)),
        ("expanded", ShownValue::Flag(flag)) => Some(SpreadsheetFilterEdit::Expanded(*flag)),
        ("column", ShownValue::Text(column)) => Some(SpreadsheetFilterEdit::Column(column.clone())),
        ("operation", ShownValue::Choice(identifier)) => {
            SpreadsheetFilterOperation::of_identifier(identifier).map(SpreadsheetFilterEdit::Operation)
        }
        ("threshold", _) => number.map(SpreadsheetFilterEdit::Threshold),
        _ => {
            let component = words_after(field, &["value"], '.')?.parse().ok()?;

            number.map(|number| SpreadsheetFilterEdit::Value { component, number })
        }
    }
}

pub fn parse_property(path: &str, shown: &ShownValue) -> Option<SpreadsheetCommand> {
    match (path, shown) {
        (EVALUATION_PATH, ShownValue::Choice(identifier)) => {
            SpreadsheetEvaluation::of_identifier(identifier).map(SpreadsheetCommand::SetEvaluation)
        }
        (SELECTED_ONLY_PATH, ShownValue::Flag(flag)) => Some(SpreadsheetCommand::SetSelectedOnly(*flag)),
        (USE_FILTER_PATH, ShownValue::Flag(flag)) => Some(SpreadsheetCommand::SetUseFilter(*flag)),
        (INTERNAL_ATTRIBUTES_PATH, ShownValue::Flag(flag)) => {
            Some(SpreadsheetCommand::SetShowsInternalAttributes(*flag))
        }
        _ => {
            let (index, field) = words_after(path, &["spreadsheet", "row_filters"], '.')?.split_once('.')?;
            let index = index.parse().ok()?;

            parse_filter_edit(field, shown).map(|edit| SpreadsheetCommand::EditRowFilter { index, edit })
        }
    }
}

impl SpreadsheetCommand {
    pub fn operator_id(&self) -> String {
        match self {
            SpreadsheetCommand::ChooseDataset { id } => dataset_operator_id(id),
            SpreadsheetCommand::TogglePin => TOGGLE_PIN.to_owned(),
            SpreadsheetCommand::SetEvaluation(_) => EVALUATION_PATH.to_owned(),
            SpreadsheetCommand::SetSelectedOnly(_) => SELECTED_ONLY_PATH.to_owned(),
            SpreadsheetCommand::SetUseFilter(_) => USE_FILTER_PATH.to_owned(),
            SpreadsheetCommand::SetShowsInternalAttributes(_) => INTERNAL_ATTRIBUTES_PATH.to_owned(),
            SpreadsheetCommand::AddRowFilter => ADD_ROW_FILTER.to_owned(),
            SpreadsheetCommand::RemoveRowFilter { index } => remove_filter_operator_id(*index),
            SpreadsheetCommand::EditRowFilter { index, .. } => format!("{ROW_FILTERS_PREFIX}{index}"),
            SpreadsheetCommand::SetColumnWidth { name, width_points } => column_width_operator_id(name, *width_points),
            SpreadsheetCommand::MoveColumn { name, target } => column_move_operator_id(name, *target),
        }
    }
}
