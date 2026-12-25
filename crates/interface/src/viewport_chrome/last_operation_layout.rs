use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::form_table::form_of_table;
use crate::app_windows::options_windows::option_rows::OPTIONS_LIST_PREFIX;
use crate::panels::panel_row::{PanelLayout, RegionLayout};
use crate::viewport_chrome::bevel_profile::{
    CUSTOM_PROFILE_TYPE, OPERATION_PROFILE_CONTROL_ID, PROFILE_CURVE_KEY, with_profile_curve,
};
use crate::viewport_chrome::last_operation_fields::{
    AXIS_NAMES, AXIS_SEPARATOR, FieldControl, OperationField, operation_fields_of,
};
use crate::viewport_chrome::popover_transform::insert_list_members;
use crate::viewport_chrome::setting_path::SettingOwner;
use crate::viewport_chrome::setting_path::{LIST_MEMBER_SEPARATOR, OPERATION_SETTING_PREFIX};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;

pub const LAST_OPERATION_PANEL_ID: &str = "adjust_last_operation";
pub const NODE_TOOL_KIND: &str = "execute_node_group";
pub const NODE_TOOL_TABLE: &str = "operation.node_tool";
pub const NODE_TOOL_INPUT_PREFIX: &str = "inputs.";
const VECTOR_BOUNDS: &str = "-1e9\t1e9\t3";
const FORM_HEADER: &str = "form";
pub const HEADLESS_FLAG: &str = "headless";
const CLOSED_FLAG: &str = "closed";

#[derive(Clone, Debug, PartialEq)]
pub enum NodeToolControl {
    Toggle,
    Number { minimum: f64, maximum: f64 },
    Whole { minimum: f64, maximum: f64 },
    Vector { length: u8 },
    Colour,
    Text,
    Listed { options: Vec<ChoiceOption> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeToolInput {
    pub identifier: String,
    pub label: String,
    pub control: NodeToolControl,
}

pub fn operation_path(key: &str) -> String {
    format!("{OPERATION_SETTING_PREFIX}{key}")
}

pub fn axis_path(key: &str, axis: usize) -> String {
    format!("{OPERATION_SETTING_PREFIX}{key}{AXIS_SEPARATOR}{axis}")
}

pub fn node_tool_input_path(identifier: &str) -> String {
    format!("{OPERATION_SETTING_PREFIX}{NODE_TOOL_INPUT_PREFIX}{identifier}")
}

fn listed_options(
    snapshot: &ViewportChromeSnapshot,
    path: &str,
    fallback: &[(&'static str, &'static str)],
) -> Vec<ChoiceOption> {
    snapshot.panels.choices.get(path).cloned().unwrap_or_else(|| {
        fallback
            .iter()
            .map(|(identifier, label)| ChoiceOption {
                identifier: (*identifier).to_owned(),
                label: (*label).to_owned(),
                icon: None,
                tooltip: None,
                arrives: None,
            })
            .collect()
    })
}

pub struct FieldPaths<'paths> {
    pub path_of: &'paths dyn Fn(&str) -> String,
    pub axis_path_of: &'paths dyn Fn(&str, usize) -> String,
}

const OPERATION_PATHS: FieldPaths<'static> = FieldPaths { path_of: &operation_path, axis_path_of: &axis_path };

pub struct FieldForm {
    pub lines: String,
    pub values: AppWindowSnapshot,
}

impl FieldForm {
    pub fn new(panel_id: &str, title: &str, flags: &str) -> FieldForm {
        FieldForm {
            lines: format!("{FORM_HEADER}\npanel\t{panel_id}\t{title}\t{flags}\n"),
            values: AppWindowSnapshot::default(),
        }
    }

    pub fn line(&mut self, depth: usize, kind: &str, arguments: &[&str]) {
        self.lines.push_str(&format!("node\tbody\t{depth}\t\t{kind}\t{}\n", arguments.join("\t")));
    }

    fn listed(&mut self, path: &str, options: Vec<ChoiceOption>) {
        let entries: Vec<ListedEntry> = options
            .into_iter()
            .map(|option| ListedEntry { id: option.identifier, label: option.label, ..ListedEntry::default() })
            .collect();

        self.values.lists.insert(format!("{OPTIONS_LIST_PREFIX}{path}"), entries.into());
    }

    pub fn panel(self) -> Option<PanelLayout> {
        form_of_table(&self.lines, &self.values).panels.iter().next().cloned()
    }
}

fn options_text(options: &[(&str, &str)]) -> String {
    options.iter().map(|(identifier, title)| format!("{identifier}={title}")).collect::<Vec<_>>().join("|")
}

pub fn write_field(
    form: &mut FieldForm,
    snapshot: &ViewportChromeSnapshot,
    field: &OperationField,
    label: &str,
    paths: &FieldPaths<'_>,
    depth: usize,
) {
    let path = (paths.path_of)(field.key);

    match &field.control {
        FieldControl::Toggle => form.line(depth, "toggle", &[&path, label]),
        FieldControl::Choice { options } => form.line(depth, "choice", &[&path, label, &options_text(options)]),
        FieldControl::Listed { options } => {
            form.listed(&path, listed_options(snapshot, &path, options));
            form.line(depth, "options_choice", &[&path, label, &path]);
        }
        FieldControl::Flags { options } => {
            form.line(depth, "spaced_column", &[]);
            form.line(depth + 1, "label", &[label]);
            form.line(depth + 1, "row", &[]);

            for (identifier, title) in options {
                form.line(depth + 2, "toggle", &[&format!("{path}{LIST_MEMBER_SEPARATOR}{identifier}"), title]);
            }
        }
        FieldControl::Axes => {
            form.line(depth, "spaced_row", &[]);
            form.line(depth + 1, "label", &[label]);

            for (axis, title) in AXIS_NAMES.iter().enumerate() {
                form.line(depth + 1, "toggle", &[&(paths.axis_path_of)(field.key, axis), title]);
            }
        }
        FieldControl::Number { minimum, maximum, precision } => form.line(
            depth,
            "real",
            &[&path, label, &minimum.to_string(), &maximum.to_string(), "0.1", &precision.to_string()],
        ),
        FieldControl::Whole { minimum, maximum } => {
            form.line(depth, "whole", &[&path, label, &minimum.to_string(), &maximum.to_string()])
        }
        FieldControl::Degrees { minimum, maximum } => {
            form.line(depth, "real", &[&path, label, &minimum.to_string(), &maximum.to_string(), "1", "1", "°"])
        }
        FieldControl::Text => form.line(depth, "text", &[&path, label]),
        FieldControl::Note { shown } => {
            form.line(depth, "row", &[]);
            form.line(depth + 1, "label", &[label]);
            form.line(depth + 1, "label", &[shown]);
        }
        FieldControl::Vector { length, .. } => {
            form.line(depth, "vector", &[&path, label, &length.to_string(), VECTOR_BOUNDS])
        }
    }
}

pub fn write_shown_field(
    form: &mut FieldForm,
    snapshot: &ViewportChromeSnapshot,
    field: &OperationField,
    values: &HashMap<String, ShownValue>,
    paths: &FieldPaths<'_>,
) {
    let path_of = |key: &str| (paths.path_of)(key);
    if !field.is_shown(values, path_of) {
        return;
    }

    let label = field.shown_label(values, path_of);

    if field.is_enabled(values, path_of) {
        write_field(form, snapshot, field, label, paths, 0);
    } else {
        form.line(0, "disabled", &[]);
        write_field(form, snapshot, field, label, paths, 1);
    }
}

fn write_node_tool_input(form: &mut FieldForm, input: &NodeToolInput) {
    let path = node_tool_input_path(&input.identifier);
    let label = input.label.as_str();

    match &input.control {
        NodeToolControl::Toggle => form.line(0, "toggle", &[&path, label]),
        NodeToolControl::Number { minimum, maximum } => {
            form.line(0, "real", &[&path, label, &minimum.to_string(), &maximum.to_string(), "0.1", "3"])
        }
        NodeToolControl::Whole { minimum, maximum } => {
            form.line(0, "whole", &[&path, label, &minimum.to_string(), &maximum.to_string()])
        }
        NodeToolControl::Vector { length } => {
            form.line(0, "vector", &[&path, label, &length.to_string(), VECTOR_BOUNDS])
        }
        NodeToolControl::Colour => form.line(0, "colour", &[&path, label, "0"]),
        NodeToolControl::Text => form.line(0, "text", &[&path, label]),
        NodeToolControl::Listed { options } => {
            form.listed(&path, options.clone());
            form.line(0, "options_choice", &[&path, label, &path]);
        }
    }
}

pub fn node_tool_layout(inputs: &[NodeToolInput]) -> RegionLayout {
    let mut form = FieldForm::new(NODE_TOOL_TABLE, "", HEADLESS_FLAG);

    for input in inputs {
        write_node_tool_input(&mut form, input);
    }

    let panels: Vec<PanelLayout> = form.panel().into_iter().collect();

    RegionLayout { panels: panels.into(), property_split: true }
}

fn node_tool_panel(snapshot: &ViewportChromeSnapshot) -> Option<&PanelLayout> {
    snapshot.panels.table_layouts.get(NODE_TOOL_TABLE).and_then(|layout| layout.panels.iter().next())
}

pub fn last_operation_layout(
    snapshot: &ViewportChromeSnapshot,
    values: &HashMap<String, ShownValue>,
) -> Option<RegionLayout> {
    let facts = snapshot.panels.last_operation.as_ref()?;
    let mut form = FieldForm::new(LAST_OPERATION_PANEL_ID, &facts.label, if facts.open { "" } else { CLOSED_FLAG });

    if facts.kind != NODE_TOOL_KIND {
        for field in operation_fields_of(&facts.kind)? {
            write_shown_field(&mut form, snapshot, field, values, &OPERATION_PATHS);
        }
    }

    let custom_bevel = facts.kind == "bevel_elements"
        && matches!(
            values.get(&operation_path("profile_type")),
            Some(ShownValue::Choice(chosen) | ShownValue::Text(chosen)) if chosen == CUSTOM_PROFILE_TYPE
        );

    if let Some(profile) = snapshot.panels.tool_header.bevel_profile.as_ref().filter(|_| custom_bevel) {
        form.values = with_profile_curve(std::mem::take(&mut form.values), profile);
        form.line(0, "curve", &[OPERATION_PROFILE_CONTROL_ID, PROFILE_CURVE_KEY]);
    }

    let mut panel = form.panel()?;

    if facts.kind == NODE_TOOL_KIND {
        panel.body = node_tool_panel(snapshot).map(|tool| tool.body.clone()).unwrap_or_default();
    }

    Some(RegionLayout { panels: vec![panel].into(), property_split: true })
}

pub fn shown_for(field: &OperationField, found: Option<&ShownValue>) -> ShownValue {
    match (found, &field.control) {
        (Some(ShownValue::Text(text) | ShownValue::Choice(text)), FieldControl::Choice { .. })
        | (Some(ShownValue::Text(text) | ShownValue::Choice(text)), FieldControl::Listed { .. }) => {
            ShownValue::Choice(text.clone())
        }
        (Some(ShownValue::Whole(whole)), FieldControl::Listed { .. }) => ShownValue::Choice(whole.to_string()),
        (Some(ShownValue::Choice(text)), FieldControl::Text | FieldControl::Flags { .. }) => {
            ShownValue::Text(text.clone())
        }
        (Some(ShownValue::Real(real)), FieldControl::Whole { .. }) => ShownValue::Whole(real.round() as i64),
        (Some(ShownValue::Whole(whole)), FieldControl::Number { .. } | FieldControl::Degrees { .. }) => {
            ShownValue::Real(*whole as f64)
        }
        (Some(found), _) if *found != ShownValue::Missing => found.clone(),
        _ => field.default_shown(),
    }
}

fn insert_axes(values: &mut HashMap<String, ShownValue>, snapshot: &ViewportChromeSnapshot, field: &OperationField) {
    let defaults = field.axis_defaults();

    for (axis, fallback) in defaults.into_iter().enumerate() {
        let path = axis_path(field.key, axis);
        let shown = match snapshot.panels.values.get(&path) {
            Some(ShownValue::Flag(flag)) => *flag,
            _ => fallback,
        };

        values.insert(path, ShownValue::Flag(shown));
    }
}

pub fn last_operation_values(snapshot: &ViewportChromeSnapshot) -> HashMap<String, ShownValue> {
    let mut values: HashMap<String, ShownValue> = snapshot
        .panels
        .values
        .iter()
        .filter(|(path, _)| SettingOwner::parse(path) == SettingOwner::Operation)
        .map(|(path, shown)| (path.clone(), shown.clone()))
        .collect();
    let Some(fields) = snapshot.panels.last_operation.as_ref().and_then(|facts| operation_fields_of(&facts.kind))
    else {
        return values;
    };

    for field in fields {
        let path = operation_path(field.key);

        match &field.control {
            FieldControl::Axes => insert_axes(&mut values, snapshot, field),
            FieldControl::Flags { options } => {
                let shown = shown_for(field, snapshot.panels.values.get(&path));
                let members: Vec<&str> = options.iter().map(|(identifier, _)| *identifier).collect();

                values.insert(path.clone(), shown);
                insert_list_members(&mut values, &path, &members);
            }
            _ => {
                let shown = shown_for(field, snapshot.panels.values.get(&path));

                values.insert(path, shown);
            }
        }
    }

    values
}
