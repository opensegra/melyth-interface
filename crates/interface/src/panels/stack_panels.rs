use melyth_interface_draw::layout_tree::PropertyControl;

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::effect_layouts::effect_layout;
use crate::panels::layout_table::{CardLayout, CardSubpanel};
use crate::panels::line_style_layouts::line_style_layout;
use crate::panels::modifier_layouts::modifier_layout;
use crate::panels::node_modifier_panel::node_modifier_nodes;
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_tables::panels_of_tab;
use crate::panels::properties_content::{PropertiesContent, StackEntry, StackKind};
use crate::panels::property_definitions::definitions_of_owner;
use crate::panels::shown_condition::Condition;
use crate::panels::stack_operator::{StackOperator, StackVerb};
use crate::panels::strip_modifier_layouts::{is_sound_modifier, strip_modifier_layout};
use crate::panels::template_texts::{TemplateText, template_pairs, template_text, template_words};

fn header_toggles(entry: &StackEntry, toggles: TemplateText) -> Vec<PanelRow> {
    template_pairs(toggles).map(|(field, icon)| header_toggle(format!("{}.{field}", entry.path), icon)).collect()
}

fn header_toggle(path: String, icon: &str) -> PanelRow {
    PanelRow::Property {
        field: PanelField::of(path),
        label: String::new(),
        control: PropertyControl::Toggle,
        icon: Some(icon.to_owned()),
        enabled: true,
    }
}

fn header_operators(kind: StackKind, index: usize, count: usize) -> Vec<PanelRow> {
    StackVerb::ALL
        .into_iter()
        .filter(|verb| verb.is_offered_by(kind))
        .map(|verb| {
            let enabled = match verb {
                StackVerb::MoveUp => index > 0,
                StackVerb::MoveDown => index + 1 < count,
                _ => true,
            };

            PanelRow::Operator {
                operation: PressedOperation::Stack(StackOperator { kind, verb, index }),
                label: verb.label().to_owned(),
                icon: Some(verb.icon().to_owned()),
                enabled,
            }
        })
        .collect()
}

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

pub fn stack_panels(kind: StackKind, content: &PropertiesContent, tab: &str) -> Vec<PanelDefinition> {
    let entries = content.stack(kind);

    entries
        .iter()
        .enumerate()
        .flat_map(|(index, entry)| match kind {
            StackKind::Modifier => modifier_panels(entry, index, entries.len(), tab, content),
            StackKind::ObjectConstraint | StackKind::BoneConstraint => {
                constraint_panels(kind, entry, index, entries.len(), tab)
            }
            StackKind::StripModifier => strip_modifier_panels(entry, index, entries.len(), tab, content),
            StackKind::ShaderEffect => effect_panels(entry, index, entries.len(), tab, content),
            StackKind::LineStyle(_) | StackKind::StyleModule => {
                line_style_panels((kind, entry, index, entries.len()), tab, content)
            }
        })
        .collect()
}

fn modifier_panels(
    entry: &StackEntry,
    index: usize,
    count: usize,
    tab: &str,
    content: &PropertiesContent,
) -> Vec<PanelDefinition> {
    let mut header = header_toggles(entry, TemplateText::StackModifierToggles);

    header.extend(header_operators(StackKind::Modifier, index, count));

    let panel_id = format!("{}.{index}", StackKind::Modifier.id());
    let mut layout = modifier_layout(&entry.struct_name, &entry.path, index, content);
    let is_nodes_modifier = entry.struct_name == template_text(TemplateText::StackNodesModifier);
    let body = match (&mut layout, is_nodes_modifier) {
        (_, true) => content
            .node_modifier_of(index)
            .map(|listed| node_modifier_nodes(&entry.path, index, listed))
            .unwrap_or_default(),
        (Some(found), false) => std::mem::take(&mut found.body),
        (None, false) => listed_settings(entry),
    };
    let mut panels = vec![PanelDefinition {
        id: panel_id.clone(),
        tab: tab.to_owned(),
        title: entry.name.clone(),
        parent: None,
        closed_at_first: false,
        hides_header: false,
        shown_when: None,
        header,
        body,
    }];

    panels.extend(subpanels_of(&panel_id, tab, layout.map(|found| found.subpanels).unwrap_or_default()));

    panels
}

fn subpanels_of(panel_id: &str, tab: &str, subpanels: Vec<CardSubpanel>) -> Vec<PanelDefinition> {
    subpanels
        .into_iter()
        .enumerate()
        .map(|(number, subpanel)| PanelDefinition {
            id: format!("{panel_id}.{number}"),
            tab: tab.to_owned(),
            title: subpanel.title,
            parent: Some(subpanel.parent.map_or_else(|| panel_id.to_owned(), |parent| format!("{panel_id}.{parent}"))),
            closed_at_first: subpanel.closed_at_first,
            hides_header: false,
            shown_when: subpanel.condition.map(Condition::from),
            header: subpanel.header,
            body: subpanel.body,
        })
        .collect()
}

fn strip_modifier_panels(
    entry: &StackEntry,
    index: usize,
    count: usize,
    tab: &str,
    content: &PropertiesContent,
) -> Vec<PanelDefinition> {
    let toggles = if is_sound_modifier(&entry.type_identifier) {
        TemplateText::StackSoundModifierToggles
    } else {
        TemplateText::StackStripModifierToggles
    };
    let layout = strip_modifier_layout(entry, index, content);

    card_panels((StackKind::StripModifier, entry, index, count), tab, toggles, layout)
}

fn effect_panels(
    entry: &StackEntry,
    index: usize,
    count: usize,
    tab: &str,
    content: &PropertiesContent,
) -> Vec<PanelDefinition> {
    let layout = effect_layout(entry, index, content);

    card_panels((StackKind::ShaderEffect, entry, index, count), tab, TemplateText::StackEffectToggles, layout)
}

fn line_style_panels(
    (kind, entry, index, count): (StackKind, &StackEntry, usize, usize),
    tab: &str,
    content: &PropertiesContent,
) -> Vec<PanelDefinition> {
    let toggles = match kind {
        StackKind::StyleModule => TemplateText::StackModuleToggles,
        _ => TemplateText::StackLineStyleToggles,
    };

    card_panels((kind, entry, index, count), tab, toggles, line_style_layout(entry, index, content))
}

fn card_panels(
    (kind, entry, index, count): (StackKind, &StackEntry, usize, usize),
    tab: &str,
    toggles: TemplateText,
    layout: Option<CardLayout>,
) -> Vec<PanelDefinition> {
    let mut header = header_toggles(entry, toggles);

    header.extend(header_operators(kind, index, count));

    let panel_id = format!("{}.{index}", kind.id());
    let (body, subpanels) = layout.map_or_else(Default::default, |found| (found.body, found.subpanels));
    let mut panels = vec![PanelDefinition {
        id: panel_id.clone(),
        tab: tab.to_owned(),
        title: entry.name.clone(),
        parent: None,
        closed_at_first: false,
        hides_header: false,
        shown_when: None,
        header,
        body,
    }];

    panels.extend(subpanels_of(&panel_id, tab, subpanels));

    panels
}

fn listed_settings(entry: &StackEntry) -> Vec<PanelRow> {
    definitions_of_owner(&entry.struct_name)
        .into_iter()
        .filter(|definition| {
            let identifier = definition.path.split_once('.').map_or("", |(_, identifier)| identifier);

            !template_words(TemplateText::StackBaseFields).any(|base| base == identifier)
        })
        .map(|definition| PanelRow::Property {
            field: PanelField::of(rooted_path(&definition.path, &entry.path)),
            label: definition.name.clone(),
            control: definition.control.clone(),
            icon: None,
            enabled: true,
        })
        .collect()
}

fn constraint_panels(
    kind: StackKind,
    entry: &StackEntry,
    index: usize,
    count: usize,
    tab: &str,
) -> Vec<PanelDefinition> {
    let table = format!("{}.{}", kind.id(), entry.type_identifier);
    let suffix = format!(".{index}");
    let root_at_entry = |path: &str| path.contains('.').then(|| rooted_path(path, &entry.path));
    let mut header = header_toggles(entry, TemplateText::StackConstraintToggles);

    header.extend(header_operators(kind, index, count));

    let mut panels: Vec<PanelDefinition> = panels_of_tab(&table)
        .iter()
        .map(|found| {
            let is_main = found.parent.is_none();

            PanelDefinition {
                id: format!("{}{suffix}", found.id),
                tab: tab.to_owned(),
                title: if is_main { entry.name.clone() } else { found.title.clone() },
                parent: found.parent.as_ref().map(|parent| format!("{parent}{suffix}")),
                closed_at_first: found.closed_at_first,
                hides_header: false,
                shown_when: found.shown_when.clone(),
                header: if is_main {
                    header.clone()
                } else {
                    rooted_nodes(&without_constraint_header(&found.header), &root_at_entry)
                },
                body: rooted_nodes(&found.body, &root_at_entry),
            }
        })
        .collect();

    if panels.is_empty() {
        let body = definitions_of_owner(&entry.struct_name)
            .into_iter()
            .chain(
                definitions_of_owner(template_text(TemplateText::StackConstraintOwner))
                    .into_iter()
                    .filter(|definition| definition.identifier() == template_text(TemplateText::StackInfluenceField)),
            )
            .map(|definition| PanelRow::Property {
                field: PanelField::of(rooted_path(&definition.path, &entry.path)),
                label: definition.name.clone(),
                control: definition.control.clone(),
                icon: None,
                enabled: true,
            })
            .collect();
        panels.push(PanelDefinition {
            id: format!("{}{suffix}", kind.id()),
            tab: tab.to_owned(),
            title: entry.name.clone(),
            parent: None,
            closed_at_first: false,
            hides_header: false,
            shown_when: None,
            header,
            body,
        });
    }

    panels
}

fn without_constraint_header(nodes: &[PanelRow]) -> Vec<PanelRow> {
    nodes
        .iter()
        .filter(|node| {
            !matches!(
                node,
                PanelRow::Operator {
                    operation: PressedOperation::Template { template: PanelTemplate::ConstraintHeader, .. },
                    ..
                }
            )
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, type_identifier: &str, struct_name: &str, path: &str) -> StackEntry {
        StackEntry {
            name: name.to_owned(),
            type_identifier: type_identifier.to_owned(),
            struct_name: struct_name.to_owned(),
            path: path.to_owned(),
        }
    }

    #[test]
    fn a_modifier_panel_reads_its_own_settings_under_its_path() {
        let subsurf =
            entry("Subdivision", "SUBSURF", "SubsurfModifier", "objects[\"Cube\"].modifiers[\"Subdivision\"]");
        let content = PropertiesContent { modifiers: vec![subsurf], ..PropertiesContent::default() };
        let panels = stack_panels(StackKind::Modifier, &content, "modifiers");
        let levels = panels.iter().any(|panel| {
            format!("{:?}", panel.body).contains("objects[\\\"Cube\\\"].modifiers[\\\"Subdivision\\\"].levels")
        });

        assert!(!panels.is_empty());
        assert!(levels);
        assert_eq!(panels.first().map(|panel| panel.title.as_str()), Some("Subdivision"));
    }

    #[test]
    fn a_constraint_uses_its_type_panels_with_its_name() {
        let action = entry("Action", "ACTION", "ActionConstraint", "objects[\"Cube\"].constraints[\"Action\"]");
        let content = PropertiesContent { object_constraints: vec![action], ..PropertiesContent::default() };
        let panels = stack_panels(StackKind::ObjectConstraint, &content, "constraints");

        assert_eq!(panels.len(), 3);
        assert_eq!(panels.first().map(|panel| panel.title.as_str()), Some("Action"));
        assert_eq!(panels.get(1).and_then(|panel| panel.parent.as_deref()), Some("OBJECT_PT_bActionConstraint.0"));
    }

    #[test]
    fn an_effect_panel_shows_its_settings_and_its_buttons() {
        let shadow = entry("Shadow", "FX_SHADOW", "ShaderFxShadow", "objects[\"Stroke\"].shader_effects[\"Shadow\"]");
        let content = PropertiesContent { shader_effects: vec![shadow], ..PropertiesContent::default() };
        let panels = stack_panels(StackKind::ShaderEffect, &content, "shaderfx");

        assert_eq!(panels.len(), 3);
        assert_eq!(panels[0].title, "Shadow");
        assert!(
            format!("{:?}", panels[0].body)
                .contains("objects[\\\"Stroke\\\"].shader_effects[\\\"Shadow\\\"].shadow_color")
        );
        assert!(!format!("{:?}", panels[0].header).contains("Apply"));
    }
}
