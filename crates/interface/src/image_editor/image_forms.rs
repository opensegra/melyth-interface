use std::collections::HashMap;
use std::sync::LazyLock;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::form_table::form_of_table;
use crate::hit_path::hit_list::TextEditing;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelRow;
use crate::panels::property_definitions::property_definition;
use crate::panels::row_look::RowLook;
use crate::panels::scope_shape::ScopeShape;

const IMAGE_EDITOR_PANELS: &str = include_str!("../../data/interface/forms/image_editor_panels.tsv");
const PANEL_LINE: &str = "panel\t";
const PLAIN_LOOK: &str = "form.plain";

pub const NEW_IMAGE_FORM: &str = "image_editor.form.new_image";
pub const RESIZE_IMAGE_FORM: &str = "image_editor.form.resize_image";
pub const SCULPT_OPTIONS_FORM: &str = "image_editor.form.sculpt_options";
pub const IMAGE_FORM: &str = "image_editor.form.image";
pub const UV_VERTEX_FORM: &str = "image_editor.form.uv_vertex";
pub const DISPLAY_ASPECT_FORM: &str = "image_editor.form.display_aspect";
pub const UV_CURSOR_FORM: &str = "image_editor.form.uv_cursor";
pub const OVERLAY_SUBDIVISIONS_FORM: &str = "image_editor.form.overlay_subdivisions";
pub const OVERLAY_TILES_FORM: &str = "image_editor.form.overlay_tiles";
pub const SNAP_ELEMENTS_FORM: &str = "image_editor.form.snap_elements";
pub const ACTIVE_TOOL_FORM: &str = "image_editor.form.active_tool";
pub const TOOL_SETTINGS_FORM: &str = "image_editor.form.tool_settings";
pub const PAINT_HEADER_FORM: &str = "image_editor.form.paint_header";
pub const LIST_FORM: &str = "image_editor.form.list";
pub const SCOPE_FORM: &str = "image_editor.form.scope";
pub const METADATA_FORM: &str = "image_editor.form.metadata";

pub const LABEL_TEXT: &str = "form.label";
pub const TOOLTIP_TEXT: &str = "form.tooltip";

static PANEL_TABLES: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(panel_tables);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawnRows {
    pub rows: Vec<PanelRow>,
    pub values: HashMap<String, ShownValue>,
    pub editing: Option<TextEditing>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageForm {
    snapshot: AppWindowSnapshot,
    values: HashMap<String, ShownValue>,
    editing: Option<TextEditing>,
}

fn panel_tables() -> HashMap<&'static str, &'static str> {
    let mut tables = HashMap::new();
    let mut starts: Vec<usize> = IMAGE_EDITOR_PANELS
        .match_indices(PANEL_LINE)
        .map(|(start, _)| start)
        .filter(|start| is_line_start(*start))
        .collect();

    starts.push(IMAGE_EDITOR_PANELS.len());
    for pair in starts.windows(2) {
        let table = &IMAGE_EDITOR_PANELS[pair[0]..pair[1]];
        let Some(id) = table.split('\t').nth(1) else { continue };

        tables.insert(id, table);
    }

    tables
}

pub fn recorded_tooltip(path: &str) -> Option<String> {
    let definition = property_definition(path)?;

    Some(match &definition.tooltip {
        Some(tooltip) => format!("{}: {tooltip}", definition.name),
        None => definition.name.clone(),
    })
}

fn is_line_start(start: usize) -> bool {
    start == 0 || IMAGE_EDITOR_PANELS.as_bytes().get(start - 1) == Some(&b'\n')
}

impl ImageForm {
    pub fn plain() -> Self {
        Self::default().looking(PLAIN_LOOK, RowLook::PLAIN)
    }

    pub fn shown(mut self, path: &str, shown: ShownValue) -> Self {
        self.values.insert(path.to_owned(), shown.clone());
        self.snapshot = self.snapshot.with_value(path, shown);

        self
    }

    pub fn controlled(self, path: &str, control: PropertyControl, shown: ShownValue) -> Self {
        self.controlling(path, control).shown(path, shown)
    }

    pub fn controlling(mut self, path: &str, control: PropertyControl) -> Self {
        self.snapshot = self.snapshot.with_control(path, control);
        self
    }

    pub fn flagged(mut self, key: &str, flag: bool) -> Self {
        self.snapshot = self.snapshot.with_value(key, ShownValue::Flag(flag));
        self
    }

    pub fn read(mut self, key: &str, shown: ShownValue) -> Self {
        self.snapshot = self.snapshot.with_value(key, shown);
        self
    }

    pub fn texted(mut self, key: &str, text: &str) -> Self {
        self.snapshot = self.snapshot.with_text(key, text);
        self
    }

    pub fn pressed(mut self, operation: PressedOperation) -> Self {
        self.snapshot = self.snapshot.with_operation(&operation.control_id(), operation);
        self
    }

    pub fn keyed(mut self, key: &str, operation: PressedOperation) -> Self {
        self.snapshot = self.snapshot.with_operation(key, operation);
        self
    }

    pub fn looking(mut self, key: &str, look: RowLook) -> Self {
        self.snapshot = self.snapshot.with_look(key, look);
        self
    }

    pub fn listed(mut self, name: &str, entries: Vec<ListedEntry>) -> Self {
        self.snapshot = self.snapshot.with_list(name, entries);
        self
    }

    pub fn scoped(mut self, key: &str, shape: ScopeShape) -> Self {
        self.snapshot = self.snapshot.with_scope(key, shape);
        self
    }

    pub fn edited(mut self, editing: TextEditing) -> Self {
        self.editing = Some(editing);
        self
    }

    pub fn rows(&self, panel_id: &str) -> Vec<PanelRow> {
        let Some(table) = PANEL_TABLES.get(panel_id) else { return Vec::new() };

        form_of_table(table, &self.snapshot).panels.into_vec().into_iter().flat_map(|panel| panel.body).collect()
    }

    pub fn drawn(self, panel_id: &str) -> DrawnRows {
        let rows = self.rows(panel_id);

        DrawnRows { rows, values: self.values, editing: self.editing }
    }
}

impl DrawnRows {
    pub fn extend(&mut self, more: DrawnRows) {
        self.rows.extend(more.rows);
        self.values.extend(more.values);

        if more.editing.is_some() {
            self.editing = more.editing;
        }
    }
}
