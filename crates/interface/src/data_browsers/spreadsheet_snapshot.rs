use melyth_action_values::data_keys::DataKey;
use melyth_engine_session::spreadsheet_fetch::SpreadsheetEvaluation;
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpreadsheetFilterOperation {
    #[default]
    Equal,
    Greater,
    Less,
}

impl SpreadsheetFilterOperation {
    pub const ALL: [SpreadsheetFilterOperation; 3] =
        [SpreadsheetFilterOperation::Equal, SpreadsheetFilterOperation::Greater, SpreadsheetFilterOperation::Less];

    pub fn identifier(self) -> &'static str {
        match self {
            SpreadsheetFilterOperation::Equal => "equal",
            SpreadsheetFilterOperation::Greater => "greater",
            SpreadsheetFilterOperation::Less => "less",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            SpreadsheetFilterOperation::Equal => "Equal To",
            SpreadsheetFilterOperation::Greater => "Greater Than",
            SpreadsheetFilterOperation::Less => "Less Than",
        }
    }

    pub fn sign(self) -> &'static str {
        match self {
            SpreadsheetFilterOperation::Equal => "=",
            SpreadsheetFilterOperation::Greater => ">",
            SpreadsheetFilterOperation::Less => "<",
        }
    }

    pub fn of_identifier(identifier: &str) -> Option<SpreadsheetFilterOperation> {
        SpreadsheetFilterOperation::ALL.into_iter().find(|operation| operation.identifier() == identifier)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpreadsheetObject {
    pub name: String,
    pub icon: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpreadsheetDatasetRow {
    pub id: Option<String>,
    pub label: String,
    pub icon: String,
    pub depth: u32,
    pub count: Option<usize>,
    pub active: bool,
    pub enabled: bool,
    pub tooltip: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SpreadsheetCellShown {
    Numbers(Vec<String>),
    Text(String),
    Flag(bool),
    Ellipsis,
    Empty,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpreadsheetCell {
    pub shown: SpreadsheetCellShown,
    pub tooltip: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpreadsheetColumnShape {
    pub name: String,
    pub width_points: f32,
    pub components: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpreadsheetLoadedRows {
    pub first_row: usize,
    pub row_labels: Vec<u32>,
    pub cells_by_column: Vec<Vec<SpreadsheetCell>>,
}

impl SpreadsheetLoadedRows {
    pub fn row_range(&self) -> Range<usize> {
        self.first_row..self.first_row + self.row_labels.len()
    }

    pub fn cell(&self, column: usize, row: usize) -> Option<&SpreadsheetCell> {
        let offset = row.checked_sub(self.first_row)?;

        self.cells_by_column.get(column)?.get(offset)
    }

    pub fn row_label(&self, row: usize) -> Option<u32> {
        let offset = row.checked_sub(self.first_row)?;

        self.row_labels.get(offset).copied()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpreadsheetFilterShown {
    pub column: String,
    pub operation: SpreadsheetFilterOperation,
    pub values: Vec<f64>,
    pub threshold: f64,
    pub enabled: bool,
    pub expanded: bool,
    pub column_found: bool,
    pub is_flag: bool,
    pub is_decimal: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpreadsheetSnapshot {
    pub object: Option<SpreadsheetObject>,
    pub reads: Vec<DataKey>,
    pub evaluation: SpreadsheetEvaluation,
    pub shows_only_selected: bool,
    pub selection_filter_available: bool,
    pub shows_internal_attributes: bool,
    pub uses_filter: bool,
    pub shows_datasets: bool,
    pub shows_filters_panel: bool,
    pub is_pinned: bool,
    pub datasets: Vec<SpreadsheetDatasetRow>,
    pub columns: Vec<SpreadsheetColumnShape>,
    pub engine_columns: Vec<(String, usize)>,
    pub total_rows: usize,
    pub unfiltered_rows: Option<usize>,
    pub loaded: SpreadsheetLoadedRows,
    pub filters: Vec<SpreadsheetFilterShown>,
}

impl SpreadsheetSnapshot {
    pub fn unfiltered_row_count(&self) -> usize {
        self.unfiltered_rows.unwrap_or(self.total_rows)
    }

    pub fn footer_summary(&self) -> String {
        match self.unfiltered_rows {
            Some(unfiltered) => {
                format!("Rows: {} / {}   |   Columns: {}", self.total_rows, unfiltered, self.columns.len())
            }
            None => format!("Rows: {}   |   Columns: {}", self.total_rows, self.columns.len()),
        }
    }
}
