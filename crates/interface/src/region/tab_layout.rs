use std::collections::HashMap;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::property_standing::PropertyStanding;
use crate::panels::content_panels::panels_with_content;
use crate::panels::data_block_template::with_static_templates;
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::properties_content::{KeyframeDecorator, PropertiesContent};
use crate::panels::row_availability::arriving_tooltip;
use crate::panels::shown_condition::{condition_paths, is_condition_met};
use crate::panels::shown_panels::shown_panel_ids_of;
use crate::panels::template_texts::{TemplateText, template_text};
use crate::panels::transform_lock_rows::keyframe_decorator;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};
use crate::region::live_property::LiveProperty;
use crate::region::scene_rigid_body_world::with_rigid_body_world;

pub fn panels_of_tab(tab: &str, content: &PropertiesContent) -> Vec<PanelDefinition> {
    if tab == template_text(TemplateText::SceneTab) {
        return with_rigid_body_world(with_static_templates(panels_with_content(tab, content), content), content);
    }

    let table_tab = template_text(TemplateText::ViewLayerTableTab);

    if tab == template_text(TemplateText::ViewLayerTab) || tab == table_tab {
        return with_static_templates(panels_with_content(table_tab, content), content);
    }

    panels_with_content(tab, content)
}

pub fn panels_of_tabs(tabs: &[&str], content: &PropertiesContent) -> Vec<PanelDefinition> {
    tabs.iter().flat_map(|tab| panels_of_tab(tab, content)).collect()
}

pub fn property_paths_of(panels: &[PanelDefinition]) -> Vec<String> {
    let mut paths = Vec::new();

    for panel in panels {
        if let Some(condition) = &panel.shown_when {
            paths.extend(condition_paths(condition));
        }

        collect_paths(&panel.header, &mut paths);
        collect_paths(&panel.body, &mut paths);
    }

    paths.sort();
    paths.dedup();

    paths
}

fn collect_paths(nodes: &[PanelRow], paths: &mut Vec<String>) {
    for node in nodes {
        match node {
            PanelRow::Property { field: path, .. } => paths.push(path.path().to_owned()),
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children } => collect_paths(children, paths),
            PanelRow::Shown { condition, children }
            | PanelRow::ActiveWhen { condition, children }
            | PanelRow::EnabledWhen { condition, children } => {
                paths.extend(condition_paths(condition));
                collect_paths(children, paths);
            }
            PanelRow::Tooltip { children, .. }
            | PanelRow::Inactive { children }
            | PanelRow::Pulldown { children }
            | PanelRow::Bar { children }
            | PanelRow::Presented { children, .. }
            | PanelRow::Indented { children, .. } => collect_paths(children, paths),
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
}

pub fn region_layout_of(
    panels: &[PanelDefinition],
    opened: &HashMap<String, bool>,
    live: &HashMap<String, LiveProperty>,
    values: &HashMap<String, ShownValue>,
    states: &PanelStateContext,
) -> RegionLayout {
    build_region_layout(panels, opened, &LiveValues { live, values, states, standings: None, keeps_closed_rows: true })
}

pub fn visible_region_layout_of(
    panels: &[PanelDefinition],
    opened: &HashMap<String, bool>,
    live: &HashMap<String, LiveProperty>,
    values: &HashMap<String, ShownValue>,
    (states, standings): (&PanelStateContext, &HashMap<String, PropertyStanding>),
) -> RegionLayout {
    build_region_layout(
        panels,
        opened,
        &LiveValues { live, values, states, standings: Some(standings), keeps_closed_rows: false },
    )
}

fn build_region_layout(
    panels: &[PanelDefinition],
    opened: &HashMap<String, bool>,
    live_values: &LiveValues<'_>,
) -> RegionLayout {
    let standing_ids = shown_panel_ids_of(panels, live_values.states, live_values.values);
    let shown: Vec<&PanelDefinition> = panels.iter().filter(|panel| standing_ids.contains(panel.id.as_str())).collect();
    let top = shown
        .iter()
        .filter(|panel| panel.parent.as_deref().is_none_or(|parent| !standing_ids.contains(parent)))
        .map(|panel| panel_layout_of(panel, &shown, opened, live_values))
        .collect::<Vec<_>>();

    RegionLayout { panels: top.into(), property_split: true }
}

struct LiveValues<'live> {
    live: &'live HashMap<String, LiveProperty>,
    values: &'live HashMap<String, ShownValue>,
    states: &'live PanelStateContext,
    standings: Option<&'live HashMap<String, PropertyStanding>>,
    keeps_closed_rows: bool,
}

fn panel_layout_of(
    panel: &PanelDefinition,
    shown: &[&PanelDefinition],
    opened: &HashMap<String, bool>,
    live_values: &LiveValues,
) -> PanelLayout {
    let closed = !opened.get(&panel.id).copied().unwrap_or(!panel.closed_at_first);
    let (body, children) = if closed && !panel.hides_header && !live_values.keeps_closed_rows {
        (Vec::new(), Vec::new())
    } else {
        let body = between_shown_rows(with_live_controls(&panel.body, live_values));
        let children = shown
            .iter()
            .filter(|child| child.parent.as_deref() == Some(panel.id.as_str()))
            .map(|child| panel_layout_of(child, shown, opened, live_values))
            .collect();

        (body, children)
    };

    PanelLayout {
        id: panel.id.clone(),
        title: panel.title.clone(),
        closed,
        hides_header: panel.hides_header,
        header: with_live_controls(&panel.header, live_values),
        body,
        children,
    }
}

fn with_live_controls(nodes: &[PanelRow], live_values: &LiveValues) -> Vec<PanelRow> {
    let mut placed = Vec::with_capacity(nodes.len());

    for node in nodes {
        place_live_node(node, live_values, &mut placed);
    }

    placed
}

fn between_shown_rows(mut placed: Vec<PanelRow>) -> Vec<PanelRow> {
    let mut follows_separator = true;

    placed.retain(|row| {
        let is_separator = matches!(row, PanelRow::Separator);
        let kept = !is_separator || !follows_separator;

        follows_separator = is_separator;

        kept
    });

    if follows_separator {
        placed.pop();
    }

    placed
}

fn live_control_in_table_shape(live: PropertyControl, table: &PropertyControl) -> PropertyControl {
    match (live, table) {
        (PropertyControl::Choice { options, .. }, PropertyControl::Choice { expanded: true, .. }) => {
            PropertyControl::Choice { options, expanded: true }
        }
        (PropertyControl::Choice { options, .. }, PropertyControl::ChoiceGrid { columns, .. }) => {
            PropertyControl::ChoiceGrid { options, columns: *columns }
        }
        (PropertyControl::Search { .. }, PropertyControl::Text) => PropertyControl::Text,
        (PropertyControl::Text, PropertyControl::Search { .. }) => table.clone(),
        (_, PropertyControl::ColourWheel) => PropertyControl::ColourWheel,
        (live, _) => live,
    }
}

fn decorator_shown_now(children: &[PanelRow], live_values: &LiveValues) -> Option<PanelRow> {
    let [PanelRow::Operator { operation: PressedOperation::Keyframe { path, .. }, .. }] = children else { return None };
    let standing = live_values.standings?.get(path).copied()?;
    let settable = live_values.live.get(path).is_none_or(|property| property.settable);
    let state = match standing {
        PropertyStanding::Changed | PropertyStanding::Animated => KeyframeDecorator::Animated,
        PropertyStanding::Keyed => KeyframeDecorator::Keyed,
        PropertyStanding::Driven => KeyframeDecorator::Driven,
        PropertyStanding::Overridden => KeyframeDecorator::Overridden,
    };

    Some(keyframe_decorator(path, state, settable))
}

fn place_live_node(node: &PanelRow, live_values: &LiveValues, placed: &mut Vec<PanelRow>) {
    let live_node = match node {
        PanelRow::Shown { condition, children } => {
            if is_condition_met(condition, live_values.values, live_values.states) {
                for child in children {
                    place_live_node(child, live_values, placed);
                }
            }

            return;
        }
        PanelRow::Property { field: path, label, control, icon, enabled } => {
            let found = live_values.live.get(path.path());

            let arrives = found.and_then(|property| property.arrives.as_deref());
            let placed_property = PanelRow::Property {
                field: path.clone(),
                label: label.clone(),
                control: found
                    .and_then(|property| property.control.clone())
                    .map_or_else(|| control.clone(), |live| live_control_in_table_shape(live, control)),
                icon: icon.clone(),
                enabled: *enabled && found.is_none_or(|property| property.settable),
            };

            match arrives {
                Some(arrival) => {
                    PanelRow::Tooltip { text: arriving_tooltip(label, arrival), children: vec![placed_property] }
                }
                None => placed_property,
            }
        }
        PanelRow::Row { children, aligned } => {
            PanelRow::Row { children: with_live_controls(children, live_values), aligned: *aligned }
        }
        PanelRow::Column { children, aligned, heading } => PanelRow::Column {
            children: between_shown_rows(with_live_controls(children, live_values)),
            aligned: *aligned,
            heading: heading.clone(),
        },
        PanelRow::Split { factor, children } => {
            PanelRow::Split { factor: *factor, children: with_live_controls(children, live_values) }
        }
        PanelRow::Boxed { children } => PanelRow::Boxed { children: with_live_controls(children, live_values) },
        PanelRow::Tooltip { text, children } => decorator_shown_now(children, live_values).unwrap_or_else(|| {
            PanelRow::Tooltip { text: text.clone(), children: with_live_controls(children, live_values) }
        }),
        PanelRow::Inactive { children } => PanelRow::Inactive { children: with_live_controls(children, live_values) },
        PanelRow::Pulldown { children } => PanelRow::Pulldown { children: with_live_controls(children, live_values) },
        PanelRow::Indented { levels, children } => {
            PanelRow::Indented { levels: *levels, children: with_live_controls(children, live_values) }
        }
        PanelRow::ActiveWhen { condition, children } => {
            let placed_children = with_live_controls(children, live_values);
            if is_condition_met(condition, live_values.values, live_values.states) {
                placed.extend(placed_children);

                return;
            }

            PanelRow::Inactive { children: placed_children }
        }
        PanelRow::EnabledWhen { condition, children } => {
            let placed_children = with_live_controls(children, live_values);

            if is_condition_met(condition, live_values.values, live_values.states) {
                placed.extend(placed_children);
            } else {
                placed.extend(placed_children.into_iter().map(disabled_node));
            }

            return;
        }
        other => other.clone(),
    };

    placed.push(live_node);
}

fn disabled_node(node: PanelRow) -> PanelRow {
    let disabled_all = |children: Vec<PanelRow>| children.into_iter().map(disabled_node).collect();

    match node {
        PanelRow::Property { field: path, label, control, icon, .. } => {
            PanelRow::Property { field: path, label, control, icon, enabled: false }
        }
        PanelRow::Operator { operation, label, icon, .. } => {
            PanelRow::Operator { operation, label, icon, enabled: false }
        }
        PanelRow::ColourRamp { control_id, stops, active, .. } => {
            PanelRow::ColourRamp { control_id, stops, active, enabled: false }
        }
        PanelRow::CurveMapping { control_id, curves, active_curve, view, .. } => {
            PanelRow::CurveMapping { control_id, curves, active_curve, view, enabled: false }
        }
        PanelRow::Row { children, aligned } => PanelRow::Row { children: disabled_all(children), aligned },
        PanelRow::Column { children, aligned, heading } => {
            PanelRow::Column { children: disabled_all(children), aligned, heading }
        }
        PanelRow::Split { factor, children } => PanelRow::Split { factor, children: disabled_all(children) },
        PanelRow::Boxed { children } => PanelRow::Boxed { children: disabled_all(children) },
        PanelRow::Shown { condition, children } => PanelRow::Shown { condition, children: disabled_all(children) },
        PanelRow::Tooltip { text, children } => PanelRow::Tooltip { text, children: disabled_all(children) },
        PanelRow::ActiveWhen { condition, children } => {
            PanelRow::ActiveWhen { condition, children: disabled_all(children) }
        }
        PanelRow::EnabledWhen { condition, children } => {
            PanelRow::EnabledWhen { condition, children: disabled_all(children) }
        }
        PanelRow::Inactive { children } => PanelRow::Inactive { children: disabled_all(children) },
        PanelRow::Pulldown { children } => PanelRow::Pulldown { children: disabled_all(children) },
        PanelRow::Indented { levels, children } => PanelRow::Indented { levels, children: disabled_all(children) },
        PanelRow::Bar { children } => PanelRow::Bar { children: disabled_all(children) },
        PanelRow::Presented { look, children } => PanelRow::Presented { look, children: disabled_all(children) },
        other @ (PanelRow::Label { .. }
        | PanelRow::StyledLabel { .. }
        | PanelRow::Separator
        | PanelRow::FlexibleSpace
        | PanelRow::Picture { .. }
        | PanelRow::Scope { .. }
        | PanelRow::Progress { .. }) => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flag(path: &str) -> PanelRow {
        PanelRow::Label { text: path.to_owned(), icon: None }
    }

    #[test]
    fn a_shown_node_keeps_its_children_only_when_its_condition_is_met() {
        let nodes = vec![PanelRow::Shown {
            condition: "scene.render.engine == \"CYCLES\"".into(),
            children: vec![flag("device")],
        }];
        let cycles = HashMap::from([("scene.render.engine".to_owned(), ShownValue::Choice("CYCLES".to_owned()))]);
        let eevee = HashMap::from([("scene.render.engine".to_owned(), ShownValue::Choice("BLENDER_EEVEE".to_owned()))]);

        let live = HashMap::new();
        let states = PanelStateContext::default();

        let cycles_values =
            LiveValues { live: &live, values: &cycles, states: &states, standings: None, keeps_closed_rows: false };
        let eevee_values =
            LiveValues { live: &live, values: &eevee, states: &states, standings: None, keeps_closed_rows: false };

        assert_eq!(with_live_controls(&nodes, &cycles_values), vec![flag("device")]);
        assert!(with_live_controls(&nodes, &eevee_values).is_empty());

        let mut paths = Vec::new();

        collect_paths(&nodes, &mut paths);
        assert_eq!(paths, vec!["scene.render.engine".to_owned()]);
    }
}
