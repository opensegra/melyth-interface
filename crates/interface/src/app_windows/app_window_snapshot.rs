use std::collections::HashMap;

use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use melyth_interface_draw::layout_tree::PropertyControl;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::row_look::RowLook;
use crate::panels::scope_shape::ScopeShape;

static MISSING_TEXT: String = String::new();

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListedEntry {
    pub id: String,
    pub label: String,
    pub detail: String,
    pub enabled: bool,
    pub picture: u64,
}

impl StoredBlock for ListedEntry {
    type Key = String;

    fn store_key(&self) -> String {
        self.id.clone()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppWindowSnapshot {
    pub values: HashMap<String, ShownValue>,
    pub texts: HashMap<String, String>,
    pub lists: HashMap<String, Store<ListedEntry>>,
    pub operations: HashMap<String, PressedOperation>,
    pub controls: HashMap<String, PropertyControl>,
    pub looks: HashMap<String, RowLook>,
    pub scopes: HashMap<String, ScopeShape>,
}

impl AppWindowSnapshot {
    pub fn flag(&self, path: &str) -> bool {
        matches!(self.values.get(path), Some(ShownValue::Flag(true)))
    }

    pub fn number(&self, path: &str) -> Option<f64> {
        match self.values.get(path)? {
            ShownValue::Whole(whole) => Some(*whole as f64),
            ShownValue::Real(real) => Some(*real),
            _ => None,
        }
    }

    pub fn choice(&self, path: &str) -> &str {
        match self.values.get(path) {
            Some(ShownValue::Choice(text) | ShownValue::Text(text)) => text,
            _ => &MISSING_TEXT,
        }
    }

    pub fn text(&self, key: &str) -> &str {
        self.texts.get(key).unwrap_or(&MISSING_TEXT)
    }

    pub fn operation(&self, key: &str) -> Option<&PressedOperation> {
        self.operations.get(key)
    }

    pub fn control(&self, key: &str) -> Option<&PropertyControl> {
        self.controls.get(key)
    }

    pub fn look(&self, key: &str) -> Option<&RowLook> {
        self.looks.get(key)
    }

    pub fn list(&self, name: &str) -> &[ListedEntry] {
        self.lists.get(name).map_or(&[], |entries| &entries[..])
    }

    pub fn listed_entry(&self, name: &str, id: &str) -> Option<&ListedEntry> {
        self.lists.get(name)?.by_name(id)
    }

    pub fn with_value(mut self, path: &str, shown: ShownValue) -> Self {
        self.values.insert(path.to_owned(), shown);

        self
    }

    pub fn with_text(mut self, key: &str, text: &str) -> Self {
        self.texts.insert(key.to_owned(), text.to_owned());

        self
    }

    pub fn of_texts(texts: &[(&str, &str)], operations: Vec<(&str, PressedOperation)>) -> Self {
        Self {
            texts: texts.iter().map(|(key, text)| ((*key).to_owned(), (*text).to_owned())).collect(),
            operations: operations.into_iter().map(|(key, operation)| (key.to_owned(), operation)).collect(),
            ..Self::default()
        }
    }

    pub fn with_operation(mut self, key: &str, operation: PressedOperation) -> Self {
        self.operations.insert(key.to_owned(), operation);

        self
    }

    pub fn with_control(mut self, key: &str, control: PropertyControl) -> Self {
        self.controls.insert(key.to_owned(), control);

        self
    }

    pub fn with_scope(mut self, key: &str, shape: ScopeShape) -> Self {
        self.scopes.insert(key.to_owned(), shape);

        self
    }

    pub fn with_look(mut self, key: &str, look: RowLook) -> Self {
        self.looks.insert(key.to_owned(), look);

        self
    }

    pub fn with_list(mut self, name: &str, entries: Vec<ListedEntry>) -> Self {
        self.lists.insert(name.to_owned(), entries.into());

        self
    }
}
