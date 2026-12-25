use std::collections::HashMap;

use crate::panels::panel_row::{PanelRow, RegionLayout};
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

fn shown_for_control(control: &PropertyControl, shown: &ShownValue) -> ShownValue {
    match (control, shown) {
        (PropertyControl::Choice { .. }, ShownValue::Text(text)) => ShownValue::Choice(text.clone()),
        (PropertyControl::Number { precision: 0, .. }, ShownValue::Real(real)) => {
            ShownValue::Whole(real.round() as i64)
        }
        (PropertyControl::Number { precision: 1.., .. } | PropertyControl::Slider { .. }, ShownValue::Whole(whole)) => {
            ShownValue::Real(*whole as f64)
        }
        (PropertyControl::Toggle, ShownValue::Whole(whole)) => ShownValue::Flag(*whole != 0),
        _ => shown.clone(),
    }
}

fn match_node_kinds(node: &PanelRow, raw: &HashMap<String, ShownValue>, matched: &mut HashMap<String, ShownValue>) {
    match node {
        PanelRow::Property { field: path, control, .. } => {
            if let Some(shown) = raw.get(path.path()) {
                matched.insert(path.path().to_owned(), shown_for_control(control, shown));
            }
        }
        PanelRow::Row { children, .. }
        | PanelRow::Column { children, .. }
        | PanelRow::Split { children, .. }
        | PanelRow::Boxed { children }
        | PanelRow::Shown { children, .. }
        | PanelRow::Tooltip { children, .. }
        | PanelRow::ActiveWhen { children, .. }
        | PanelRow::EnabledWhen { children, .. }
        | PanelRow::Indented { children, .. }
        | PanelRow::Inactive { children }
        | PanelRow::Bar { children }
        | PanelRow::Presented { children, .. }
        | PanelRow::Pulldown { children } => {
            for child in children {
                match_node_kinds(child, raw, matched);
            }
        }
        PanelRow::Operator { .. }
        | PanelRow::Label { .. }
        | PanelRow::StyledLabel { .. }
        | PanelRow::Separator
        | PanelRow::FlexibleSpace
        | PanelRow::Picture { .. }
        | PanelRow::Scope { .. }
        | PanelRow::Progress { .. }
        | PanelRow::ColourRamp { .. }
        | PanelRow::CurveMapping { .. } => {}
    }
}

pub fn values_matched_to_controls(
    layout: &RegionLayout,
    raw: &HashMap<String, ShownValue>,
) -> HashMap<String, ShownValue> {
    let mut matched = raw.clone();

    for panel in &layout.panels {
        for node in panel.header.iter().chain(&panel.body) {
            match_node_kinds(node, raw, &mut matched);
        }
    }

    matched
}
