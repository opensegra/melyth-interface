use melyth_interface_draw::layout_tree::PropertyControl;

use crate::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};

fn holds(text: &str, query: &str) -> bool {
    text.to_lowercase().contains(query)
}

fn node_matches(node: &PanelRow, query: &str) -> bool {
    match node {
        PanelRow::Property { label, control, .. } => holds(label, query) || control_matches(control, query),
        PanelRow::Operator { label, .. } => holds(label, query),
        PanelRow::Label { text, .. } | PanelRow::StyledLabel { text, .. } | PanelRow::Progress { text, .. } => {
            holds(text, query)
        }
        PanelRow::Separator | PanelRow::FlexibleSpace | PanelRow::Picture { .. } | PanelRow::Scope { .. } => false,
        PanelRow::ColourRamp { control_id, .. } | PanelRow::CurveMapping { control_id, .. } => holds(control_id, query),
        PanelRow::Row { children, .. }
        | PanelRow::Column { children, .. }
        | PanelRow::Split { children, .. }
        | PanelRow::Boxed { children }
        | PanelRow::Shown { children, .. }
        | PanelRow::Tooltip { children, .. }
        | PanelRow::ActiveWhen { children, .. }
        | PanelRow::EnabledWhen { children, .. }
        | PanelRow::Inactive { children }
        | PanelRow::Pulldown { children }
        | PanelRow::Bar { children }
        | PanelRow::Presented { children, .. }
        | PanelRow::Indented { children, .. } => children.iter().any(|child| node_matches(child, query)),
    }
}

fn control_matches(control: &PropertyControl, query: &str) -> bool {
    match control {
        PropertyControl::Choice { options, .. }
        | PropertyControl::ChoiceGrid { options, .. }
        | PropertyControl::IconView { options, .. }
        | PropertyControl::Search { options } => options.iter().any(|option| holds(&option.label, query)),
        _ => false,
    }
}

fn group_dimmed(node: PanelRow, query: &str) -> PanelRow {
    if node_matches(&node, query) || matches!(node, PanelRow::Separator) {
        return node;
    }

    PanelRow::Inactive { children: vec![node] }
}

fn filtered_panel(panel: &PanelLayout, query: &str) -> Option<PanelLayout> {
    let title_matches = holds(&panel.title, query);
    let children: Vec<PanelLayout> = panel.children.iter().filter_map(|child| filtered_panel(child, query)).collect();
    let body_matches = panel.body.iter().any(|node| node_matches(node, query));
    let header_matches = panel.header.iter().any(|node| node_matches(node, query));
    if !title_matches && !body_matches && !header_matches && children.is_empty() {
        return None;
    }

    let body = match title_matches {
        true => panel.body.clone(),
        false => panel.body.iter().cloned().map(|node| group_dimmed(node, query)).collect(),
    };

    Some(PanelLayout { closed: false, body, children, ..panel.clone() })
}

pub fn filtered_region(layout: RegionLayout, query: &str) -> RegionLayout {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return layout;
    }

    let panels = layout.panels.iter().filter_map(|panel| filtered_panel(panel, &query)).collect::<Vec<_>>();

    RegionLayout { panels: panels.into(), ..layout }
}
