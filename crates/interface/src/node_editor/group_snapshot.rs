use crate::node_editor::node_row_snapshot::{DrawnRow, RowChoice};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InterfaceEntry {
    pub identifier: String,
    pub is_panel: bool,
    pub name: String,
    pub depth: usize,
    pub is_input: bool,
    pub socket_type: Option<String>,
    pub settings: Vec<DrawnRow>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupSnapshot {
    pub name: String,
    pub description: String,
    pub color_tag: String,
    pub color_tag_choices: Vec<RowChoice>,
    pub default_node_width: f64,
    pub shows_manage_panel: bool,
    pub is_modifier: bool,
    pub is_tool: bool,
    pub is_geometry: bool,
    pub is_compositor: bool,
    pub is_strip_modifier: bool,
    pub interface: Vec<InterfaceEntry>,
    pub active_item: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListedItem {
    pub name: String,
    pub socket_type: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemList {
    pub key: String,
    pub title: String,
    pub items: Vec<ListedItem>,
    pub active_index: Option<usize>,
    pub active_rows: Vec<DrawnRow>,
    pub adds_only: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileOutputRow {
    pub path: Option<String>,
    pub overrides: bool,
    pub format_rows: Vec<DrawnRow>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileOutputSnapshot {
    pub format_rows: Vec<DrawnRow>,
    pub path: Option<String>,
    pub items: Vec<FileOutputRow>,
    pub active_item: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompositorSettings {
    pub device: String,
    pub precision: String,
}
