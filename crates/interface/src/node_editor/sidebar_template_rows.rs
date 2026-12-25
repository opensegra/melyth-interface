use std::collections::{BTreeSet, HashMap};

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_screen_values::node_editor_tools::NodeTool;

use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::form_table::form_of_table;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::node_editor::group_snapshot::{GroupSnapshot, ItemList};
use crate::node_editor::node_area_options::NodeAreaOptions;
use crate::node_editor::node_editor_snapshot::{DrawnNode, ReferenceChoices};
use crate::node_editor::node_row_snapshot::{DrawnRow, GizmoMark, RowSetting, ShownNodeRowKind, VectorKind};
use crate::node_editor::node_row_widgets::{choice_of_row, number_control, reference_options, row_value_path};
use crate::node_editor::node_value_path::{NodeValuePath, ViewOption};
use crate::operations::node_editor_operator::{InterfaceEdit, NodeEditorOperator, NodeItemEdit, OwnedSocketEnd};
use crate::panels::panel_row::{PanelLayout, PanelRow};

pub const GROUP_SOCKETS_PANEL: &str = "NODE_PT_node_tree_interface";
const LARGEST_MAGNITUDE: f64 = 1.0e9;
const SCRIPT_NODE: &str = "ShaderNodeScript";
const NODE_SIDEBAR_FORM: &str = include_str!("../../data/interface/forms/editor_node_sidebar.tsv");
const NODE_INPUTS_PANEL: &str = "node_inputs";
const TOOL_PANEL: &str = "tool";
const SHOWN: &str = "1";
const PIN_DETAIL: &str = "pin";
const ADDS_DETAIL: &str = "adds";

fn row_control(row: &DrawnRow, references: &ReferenceChoices) -> Option<(PropertyControl, ShownValue)> {
    let shown = match &row.setting {
        RowSetting::Absent => return None,
        RowSetting::Flag(flag) => (PropertyControl::Toggle, ShownValue::Flag(*flag)),
        RowSetting::Real(number) => (number_control(row, false), ShownValue::Real(*number)),
        RowSetting::Whole(number) => (number_control(row, true), ShownValue::Whole(*number)),
        RowSetting::Reals { numbers, kind } => (
            PropertyControl::Vector {
                length: numbers.len().min(4) as u8,
                minimum: row.minimum.unwrap_or(-LARGEST_MAGNITUDE),
                maximum: row.maximum.unwrap_or(LARGEST_MAGNITUDE),
                precision: if *kind == VectorKind::Whole { 0 } else { 3 },
                unit: None,
            },
            ShownValue::Reals(numbers.clone()),
        ),
        RowSetting::Colour(components) => (
            PropertyControl::Colour { has_alpha: true },
            ShownValue::Reals(components.iter().map(|component| f64::from(*component)).collect()),
        ),
        RowSetting::Text(text) => (PropertyControl::Text, ShownValue::Text(text.clone())),
        RowSetting::Choice(choice) => (
            PropertyControl::Choice { options: choice_of_row(row), expanded: false },
            ShownValue::Choice(choice.clone()),
        ),
        RowSetting::Reference { kind, id } => (
            PropertyControl::Choice { options: reference_options(*kind, references), expanded: false },
            ShownValue::Choice(id.map(|id| id.to_string()).unwrap_or_default()),
        ),
    };

    Some(shown)
}

#[derive(Default)]
struct TemplateForm {
    snapshot: AppWindowSnapshot,
}

impl TemplateForm {
    fn text(&mut self, key: &str, text: &str) {
        self.snapshot.texts.insert(key.to_owned(), text.to_owned());
    }

    fn operation(&mut self, key: &str, operator: NodeEditorOperator) {
        self.snapshot.operations.insert(key.to_owned(), PressedOperation::NodeEditor(operator));
    }

    fn list(&mut self, name: &str, entries: Vec<ListedEntry>) {
        self.snapshot.lists.insert(name.to_owned(), entries.into());
    }

    fn panel(self, id: &str) -> Option<PanelLayout> {
        form_of_table(NODE_SIDEBAR_FORM, &self.snapshot).panels.into_vec().into_iter().find(|panel| panel.id == id)
    }
}

fn entry_of(id: String, label: &str, detail: &str) -> ListedEntry {
    ListedEntry { id, label: label.to_owned(), detail: detail.to_owned(), enabled: true, picture: 0 }
}

pub struct TemplateRows<'rows> {
    pub values: &'rows mut HashMap<String, ShownValue>,
}

impl TemplateRows<'_> {
    fn supplied(
        &mut self,
        form: &mut TemplateForm,
        path: String,
        row: &DrawnRow,
        references: &ReferenceChoices,
    ) -> Option<ListedEntry> {
        let (control, shown) = row_control(row, references)?;

        self.values.insert(path.clone(), shown);
        form.snapshot.controls.insert(path.clone(), control);

        Some(ListedEntry { enabled: !row.inactive, ..entry_of(path, &row.title, "") })
    }

    fn supplied_settings(
        &mut self,
        form: &mut TemplateForm,
        rows: &[DrawnRow],
        references: &ReferenceChoices,
        path_of: &dyn Fn(&DrawnRow, &str) -> String,
    ) -> Vec<ListedEntry> {
        rows.iter()
            .filter_map(|row| {
                let ShownNodeRowKind::Property { name } = &row.kind else { return None };

                self.supplied(form, path_of(row, name), row, references)
            })
            .collect()
    }

    fn supply_item_list(
        &mut self,
        form: &mut TemplateForm,
        node: i32,
        list: &ItemList,
        references: &ReferenceChoices,
    ) -> ListedEntry {
        let id = format!("item_list.{}", list.key);
        let edit = |edit: NodeItemEdit| NodeEditorOperator::EditItems { node, list: list.key.clone(), edit };
        let items = list
            .items
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let row_id = format!("{id}.{index}");
                let icon = if list.active_index == Some(index) { "RADIOBUT_ON" } else { "RADIOBUT_OFF" };

                form.operation(&format!("{row_id}.remove"), edit(NodeItemEdit::Remove { index: Some(index) }));
                form.operation(&format!("{row_id}.activate"), edit(NodeItemEdit::Activate { index }));

                entry_of(row_id, &entry.name, icon)
            })
            .collect();
        let path_of = |row: &DrawnRow, name: &str| {
            NodeValuePath::ItemSetting {
                node,
                kind: row.setting.kind_word().to_owned(),
                list: list.key.clone(),
                property: name.to_owned(),
            }
            .to_path()
        };
        let active_rows = self.supplied_settings(form, &list.active_rows, references, &path_of);

        form.operation(&format!("{id}.add"), edit(NodeItemEdit::Add));
        form.operation(&format!("{id}.remove"), edit(NodeItemEdit::Remove { index: None }));
        form.operation(&format!("{id}.move_up"), edit(NodeItemEdit::MoveUp));
        form.operation(&format!("{id}.move_down"), edit(NodeItemEdit::MoveDown));
        form.text(&format!("{id}.active"), if list.active_index.is_some() { SHOWN } else { "" });
        form.list(&format!("{id}.items"), items);
        form.list(&format!("{id}.active_rows"), active_rows);

        entry_of(id, &list.title, if list.adds_only { ADDS_DETAIL } else { "" })
    }

    fn supply_file_output(&mut self, form: &mut TemplateForm, node: &DrawnNode, references: &ReferenceChoices) {
        let Some(output) = &node.file_output else { return };

        let node_id = node.identifier;
        let format_rows = output
            .format_rows
            .iter()
            .filter_map(|row| self.supplied(form, row_value_path(node_id, row)?, row, references))
            .collect();
        let paths = output
            .path
            .iter()
            .chain(output.items.iter().filter_map(|output_item| output_item.path.as_ref()))
            .enumerate()
            .map(|(index, path)| entry_of(index.to_string(), path, ""))
            .collect();
        let active =
            output.active_item.and_then(|index| output.items.get(index)).filter(|active_item| active_item.overrides);
        let path_of = |row: &DrawnRow, name: &str| {
            NodeValuePath::ItemSetting {
                node: node_id,
                kind: row.setting.kind_word().to_owned(),
                list: "file_output_items".to_owned(),
                property: name.to_owned(),
            }
            .to_path()
        };
        let item_rows = match active {
            Some(active) => self.supplied_settings(form, &active.format_rows, references, &path_of),
            None => Vec::new(),
        };

        form.text("node.file_output", SHOWN);
        form.text("node.item_format", if active.is_some() { SHOWN } else { "" });
        form.list("node.format_rows", format_rows);
        form.list("node.output_paths", paths);
        form.list("node.item_format_rows", item_rows);
    }

    fn supply_sidebar_rows(&mut self, form: &mut TemplateForm, node: &DrawnNode, references: &ReferenceChoices) {
        let node_id = node.identifier;
        let mut entries = Vec::new();

        for row in &node.sidebar_rows {
            let Some(path) = row_value_path(node_id, row) else { continue };
            let Some(entry) = self.supplied(form, path, row, references) else { continue };

            match (&row.kind, row.gizmo) {
                (ShownNodeRowKind::Socket { socket, is_input }, Some(GizmoMark::Pin)) => {
                    let pin = NodeEditorOperator::PinGizmo {
                        socket: OwnedSocketEnd { node: node_id, socket: socket.clone() },
                        is_input: *is_input,
                        pinned: !row.pinned,
                    };

                    form.operation(&format!("{}.pin", entry.id), pin);
                    form.text(&format!("{}.pin_icon", entry.id), if row.pinned { "PINNED" } else { "UNPINNED" });
                    entries.push(ListedEntry { detail: PIN_DETAIL.to_owned(), ..entry });
                }
                _ => entries.push(entry),
            }
        }

        form.list("node.sidebar_rows", entries);
    }

    pub fn node_input_rows(&mut self, node: &DrawnNode, references: &ReferenceChoices) -> Vec<PanelRow> {
        let node_id = node.identifier;
        let mut form = TemplateForm::default();

        form.text("shown.node_inputs", SHOWN);
        if node.idname == SCRIPT_NODE {
            form.text("node.script", SHOWN);
            form.operation("node.update_script", NodeEditorOperator::UpdateScript { node: node_id });
        }
        if node.syncs_sockets {
            form.text("node.syncs", SHOWN);
            form.operation("node.sockets_sync", NodeEditorOperator::SocketsSync { node: node_id });
        }

        self.supply_file_output(&mut form, node, references);
        self.supply_sidebar_rows(&mut form, node, references);

        let lists =
            node.item_lists.iter().map(|list| self.supply_item_list(&mut form, node_id, list, references)).collect();

        form.list("node.item_lists", lists);

        form.panel(NODE_INPUTS_PANEL).map(|panel| panel.body).unwrap_or_default()
    }

    pub fn tool_rows(&mut self, options: &NodeAreaOptions) -> Vec<PanelRow> {
        let path = NodeValuePath::View(ViewOption::Tool).to_path();
        let tools = NodeTool::ALL
            .iter()
            .map(|tool| ChoiceOption {
                identifier: tool.word().to_owned(),
                label: tool.title().to_owned(),
                icon: None,
                tooltip: None,
                arrives: None,
            })
            .collect();
        let mut form = TemplateForm::default();

        self.values.insert(path.clone(), ShownValue::Choice(options.tool.word().to_owned()));
        form.snapshot.controls.insert(path.clone(), PropertyControl::Choice { options: tools, expanded: false });
        form.text("shown.tool", SHOWN);
        form.text("tool.path", &path);

        form.panel(TOOL_PANEL).map(|panel| panel.body).unwrap_or_default()
    }

    pub fn group_sockets_panel(
        &mut self,
        group: &GroupSnapshot,
        references: &ReferenceChoices,
        closed: &BTreeSet<String>,
    ) -> Option<PanelLayout> {
        let interface = |edit: InterfaceEdit| NodeEditorOperator::EditInterface { edit };
        let mut form = TemplateForm::default();
        let mut sockets = Vec::new();

        for entry in &group.interface {
            let key = format!("group.interface.{}", entry.identifier);
            let icon = if group.active_item.as_deref() == Some(entry.identifier.as_str()) {
                "RADIOBUT_ON"
            } else {
                "RADIOBUT_OFF"
            };
            let side = if entry.is_panel {
                ""
            } else if entry.is_input {
                "  ›"
            } else {
                "  ‹"
            };
            let label = format!("{}{}{side}", "    ".repeat(entry.depth), entry.name);

            form.operation(
                &format!("{key}.activate"),
                interface(InterfaceEdit::SetActive { identifier: entry.identifier.clone() }),
            );
            sockets.push(entry_of(key, &label, icon));
        }

        let active =
            group.interface.iter().find(|entry| group.active_item.as_deref() == Some(entry.identifier.as_str()));
        let active_panel =
            active.filter(|entry| entry.is_panel).and_then(|entry| entry.identifier.rsplit('_').next()?.parse().ok());

        form.operation("group.add_input", interface(InterfaceEdit::AddSocket { is_input: true, panel: active_panel }));
        form.operation(
            "group.add_output",
            interface(InterfaceEdit::AddSocket { is_input: false, panel: active_panel }),
        );
        form.operation("group.add_panel", interface(InterfaceEdit::AddPanel));
        if let Some(entry) = active {
            let path_of = |row: &DrawnRow, name: &str| {
                NodeValuePath::Interface {
                    is_panel: entry.is_panel,
                    kind: row.setting.kind_word().to_owned(),
                    property: name.to_owned(),
                    identifier: entry.identifier.clone(),
                }
                .to_path()
            };
            let settings = self.supplied_settings(&mut form, &entry.settings, references, &path_of);

            form.text("group.active", SHOWN);
            form.operation("group.remove", interface(InterfaceEdit::Remove { identifier: entry.identifier.clone() }));
            form.operation(
                "group.duplicate",
                interface(InterfaceEdit::Duplicate { identifier: entry.identifier.clone() }),
            );
            form.list("group.active_settings", settings);
        }

        form.text("shown.group_sockets", SHOWN);
        form.list("group.interface", sockets);

        let mut panel = form.panel(GROUP_SOCKETS_PANEL)?;

        panel.closed = closed.contains(GROUP_SOCKETS_PANEL);

        Some(panel)
    }
}
