use crate::fields::panel_field::PanelField;
use crate::panels::panel_row::PanelRow;

pub fn rooted_path(path: &str, root: &str) -> String {
    let identifier = path.split_once('.').map_or(path, |(_, identifier)| identifier);

    format!("{root}.{identifier}")
}

pub fn rooted_nodes(nodes: &[PanelRow], root_of_path: &dyn Fn(&str) -> Option<String>) -> Vec<PanelRow> {
    nodes
        .iter()
        .map(|node| match node {
            PanelRow::Property { field: path, label, control, icon, enabled } => PanelRow::Property {
                field: PanelField::of(root_of_path(path).unwrap_or_else(|| path.path().to_owned())),
                label: label.clone(),
                control: control.clone(),
                icon: icon.clone(),
                enabled: *enabled,
            },
            PanelRow::Row { children, aligned } => {
                PanelRow::Row { children: rooted_nodes(children, root_of_path), aligned: *aligned }
            }
            PanelRow::Column { children, aligned, heading } => PanelRow::Column {
                children: rooted_nodes(children, root_of_path),
                aligned: *aligned,
                heading: heading.clone(),
            },
            PanelRow::Split { factor, children } => {
                PanelRow::Split { factor: *factor, children: rooted_nodes(children, root_of_path) }
            }
            PanelRow::Boxed { children } => PanelRow::Boxed { children: rooted_nodes(children, root_of_path) },
            PanelRow::Shown { condition, children } => {
                PanelRow::Shown { condition: condition.clone(), children: rooted_nodes(children, root_of_path) }
            }
            PanelRow::ActiveWhen { condition, children } => {
                PanelRow::ActiveWhen { condition: condition.clone(), children: rooted_nodes(children, root_of_path) }
            }
            PanelRow::EnabledWhen { condition, children } => {
                PanelRow::EnabledWhen { condition: condition.clone(), children: rooted_nodes(children, root_of_path) }
            }
            PanelRow::Tooltip { text, children } => {
                PanelRow::Tooltip { text: text.clone(), children: rooted_nodes(children, root_of_path) }
            }
            PanelRow::Inactive { children } => PanelRow::Inactive { children: rooted_nodes(children, root_of_path) },
            PanelRow::Indented { levels, children } => {
                PanelRow::Indented { levels: *levels, children: rooted_nodes(children, root_of_path) }
            }
            other => other.clone(),
        })
        .collect()
}

pub fn root_conditions(rows: &mut [PanelRow], root_of_read: &dyn Fn(&str) -> Option<String>) {
    for row in rows {
        match row {
            PanelRow::Shown { condition, children }
            | PanelRow::ActiveWhen { condition, children }
            | PanelRow::EnabledWhen { condition, children } => {
                *condition = condition.rooted(root_of_read);
                root_conditions(children, root_of_read);
            }
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Tooltip { children, .. }
            | PanelRow::Inactive { children }
            | PanelRow::Pulldown { children }
            | PanelRow::Bar { children }
            | PanelRow::Presented { children, .. }
            | PanelRow::Indented { children, .. } => root_conditions(children, root_of_read),
            _ => {}
        }
    }
}
