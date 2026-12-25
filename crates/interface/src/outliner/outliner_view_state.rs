use std::collections::BTreeMap;

use crate::outliner::outliner_snapshot::{OVERRIDE_FORM_HIERARCHIES, OVERRIDE_FORM_PROPERTIES, OpenChange};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutlinerViewOpening {
    Recursive { path: String },
    ShowActive,
    ExpandedToggle,
    OneLevel { opens: bool },
    ShowHierarchy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlinerViewState {
    pub display: String,
    pub open_state: BTreeMap<String, bool>,
    pub filter_flags: BTreeMap<String, bool>,
    pub filter_choices: BTreeMap<String, String>,
    pub search_text: String,
    pub type_filter_on: bool,
    pub type_filter_kind: String,
    pub shows_melyth_tools: bool,
    pub override_form: String,
    pub opening: Option<OutlinerViewOpening>,
    pub unsaved_open_changes: Vec<OpenChange>,
}

pub const VIEW_LAYER_DISPLAY: &str = "viewLayer";
pub const LIBRARY_OVERRIDES_DISPLAY: &str = "libraryOverrides";
pub const DATA_API_DISPLAY: &str = "dataAPI";
const FIRST_TYPE_FILTER_KIND: &str = "collections";

impl Default for OutlinerViewState {
    fn default() -> Self {
        Self::showing(VIEW_LAYER_DISPLAY)
    }
}

impl OutlinerViewState {
    pub fn showing(display: &str) -> Self {
        Self {
            display: display.to_owned(),
            open_state: BTreeMap::new(),
            filter_flags: BTreeMap::new(),
            filter_choices: BTreeMap::new(),
            search_text: String::new(),
            type_filter_on: false,
            type_filter_kind: FIRST_TYPE_FILTER_KIND.to_owned(),
            shows_melyth_tools: false,
            override_form: OVERRIDE_FORM_PROPERTIES.to_owned(),
            opening: None,
            unsaved_open_changes: Vec::new(),
        }
    }

    pub fn shows_override_hierarchies(&self) -> bool {
        self.display == LIBRARY_OVERRIDES_DISPLAY && self.override_form == OVERRIDE_FORM_HIERARCHIES
    }

    pub fn set_open(&mut self, path: &str, open: bool) {
        self.open_state.insert(path.to_owned(), open);
        self.unsaved_open_changes.push(OpenChange { path: path.to_owned(), open: Some(open) });
    }

    pub fn type_filter(&self) -> Option<&str> {
        self.type_filter_on.then_some(self.type_filter_kind.as_str())
    }
}
