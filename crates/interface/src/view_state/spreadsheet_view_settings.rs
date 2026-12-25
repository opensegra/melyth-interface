use melyth_engine_session::spreadsheet_fetch::SpreadsheetEvaluation;
use melyth_actions::node_operations::mesh_spreadsheet::MeshDomain;
use melyth_screen_values::workspace::spreadsheet_filter_rule::SpreadsheetFilterRule;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct SpreadsheetViewSettings {
    pub domain: MeshDomain,
    pub bundle_path: Vec<String>,
    pub evaluation: SpreadsheetEvaluation,
    pub shows_only_selected: bool,
    pub uses_filter: bool,
    pub shows_internal_attributes: bool,
    pub filter_rules: Vec<SpreadsheetFilterRule>,
    pub column_widths: BTreeMap<String, BTreeMap<String, f64>>,
    pub column_orders: BTreeMap<String, Vec<String>>,
    pub shows_datasets: bool,
    pub shows_filters_panel: bool,
    pub shown_part: Option<u64>,
    pub is_pinned: bool,
    pub next_filter_number: u64,
}

impl Default for SpreadsheetViewSettings {
    fn default() -> Self {
        Self {
            domain: MeshDomain::Point,
            bundle_path: Vec::new(),
            evaluation: SpreadsheetEvaluation::Evaluated,
            shows_only_selected: false,
            uses_filter: true,
            shows_internal_attributes: false,
            filter_rules: Vec::new(),
            column_widths: BTreeMap::new(),
            column_orders: BTreeMap::new(),
            shows_datasets: true,
            shows_filters_panel: false,
            shown_part: None,
            is_pinned: false,
            next_filter_number: 0,
        }
    }
}
