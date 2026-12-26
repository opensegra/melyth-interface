use melyth_action_values::operator_connection::choice::OperatorChoice;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::data_block_template::data_block_template;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::PropertiesContent;
use crate::panels::template_widgets::curve_node;

pub const ACTION_FAMILY: &str = "action";
pub const ACTION_SLOT_FAMILY: &str = "action_slot";
pub const PARTICLE_CLUMP_CURVE: &str = "particle_clump";
pub const PARTICLE_TWIST_CURVE: &str = "particle_twist";

pub fn action_row_key(family: &str, owner: &str) -> String {
    format!("{family}.{owner}")
}

pub fn tab_subject(tab_family: &str, subject: &str) -> String {
    format!("{tab_family}.{subject}")
}

pub fn with_card_templates(rows: Vec<PanelRow>, tab_family: &str, content: &PropertiesContent) -> Vec<PanelRow> {
    rows.into_iter()
        .flat_map(|row| match row {
            PanelRow::Operator {
                operation: PressedOperation::Template { template: PanelTemplate::Action, choice },
                enabled: true,
                ..
            } => action_template_rows(tab_family, &choice, content),
            PanelRow::Operator {
                operation: PressedOperation::Template { template: PanelTemplate::CurveMapping, choice },
                ..
            } if !choice.is_empty() => content.curve_of(&choice.text()).map(curve_node).into_iter().collect(),
            PanelRow::Row { children, aligned } => {
                vec![PanelRow::Row { children: with_card_templates(children, tab_family, content), aligned }]
            }
            PanelRow::Column { children, aligned, heading } => {
                vec![PanelRow::Column {
                    children: with_card_templates(children, tab_family, content),
                    aligned,
                    heading,
                }]
            }
            PanelRow::Shown { condition, children } => {
                vec![PanelRow::Shown { condition, children: with_card_templates(children, tab_family, content) }]
            }
            other => vec![other],
        })
        .collect()
}

pub fn action_template_rows(tab_family: &str, choice: &OperatorChoice, content: &PropertiesContent) -> Vec<PanelRow> {
    let subject = choice.first_name().unwrap_or(tab_family);
    let of_tab = content.animated_owner_of(&tab_subject(tab_family, subject));
    let Some(owner) = of_tab.or_else(|| content.animated_owner_of(subject)) else { return Vec::new() };

    let action_key = action_row_key(ACTION_FAMILY, owner);
    let slot_key = action_row_key(ACTION_SLOT_FAMILY, owner);
    let action_name = content.data_block_name_of(&action_key);
    let mut rows = vec![data_block_template(&action_key, content, action_name)];

    if action_name.is_some() {
        rows.push(data_block_template(&slot_key, content, content.data_block_name_of(&slot_key)));
    }

    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::properties_content::CurveContent;

    fn content_with(names: &[(&str, &str)]) -> PropertiesContent {
        PropertiesContent {
            animated_owners: vec![
                ("object".to_owned(), "object.5".to_owned()),
                ("shape_keys".to_owned(), "shape_keys.2".to_owned()),
            ],
            data_block_names: names.iter().map(|(key, path)| ((*key).to_owned(), (*path).to_owned())).collect(),
            data_block_choices: vec![(ACTION_FAMILY.to_owned(), Vec::new())],
            ..PropertiesContent::default()
        }
    }

    fn rows_text(tab_family: &str, choice: &str, content: &PropertiesContent) -> String {
        format!("{:?}", action_template_rows(tab_family, &OperatorChoice::parse_choice(choice), content))
    }

    #[test]
    fn a_tab_without_an_animated_owner_shows_nothing() {
        assert!(action_template_rows("material", &OperatorChoice::parse_choice(""), &content_with(&[])).is_empty());
    }

    #[test]
    fn an_owner_without_an_action_offers_only_new() {
        let content = content_with(&[]);
        let text = rows_text("object", "", &content);

        assert_eq!(action_template_rows("object", &OperatorChoice::parse_choice(""), &content).len(), 1);
        assert!(text.contains("template_id.action.object.5"));
        assert!(!text.contains("use_fake_user"));
    }

    #[test]
    fn an_assigned_action_shows_its_name_shield_and_slot() {
        let content = content_with(&[
            ("action.object.5", "action_block.7.name"),
            ("action_slot.object.5", "action_slot_block.7.1.name"),
        ]);
        let text = rows_text("object", "", &content);

        assert!(text.contains("action_block.7.name"));
        assert!(text.contains("action_block.7.use_fake_user"));
        assert!(text.contains("action_slot_block.7.1.name"));
        assert!(!text.contains("action_slot_block.7.1.use_fake_user"));
    }

    #[test]
    fn a_node_tree_row_shows_the_tree_of_its_own_tab() {
        let mut content = content_with(&[]);

        content.animated_owners = vec![
            ("world.node_tree".to_owned(), "node_tree.3".to_owned()),
            ("material.node_tree".to_owned(), "node_tree.4".to_owned()),
        ];

        assert!(rows_text("world", "node_tree", &content).contains("template_id.action.node_tree.3"));
        assert!(rows_text("material", "node_tree", &content).contains("template_id.action.node_tree.4"));
        assert!(action_template_rows("data", &OperatorChoice::parse_choice("node_tree"), &content).is_empty());
    }

    #[test]
    fn a_card_expands_the_action_row_inside_its_column() {
        let row = PanelRow::Operator {
            operation: PressedOperation::Template {
                template: PanelTemplate::Action,
                choice: OperatorChoice::parse_choice("shape_keys"),
            },
            label: String::new(),
            icon: None,
            enabled: true,
        };
        let column = PanelRow::Column { children: vec![row], aligned: true, heading: None };
        let expanded = with_card_templates(vec![column], "particles", &content_with(&[]));

        assert!(format!("{expanded:?}").contains("template_id.action.shape_keys.2"));
    }

    #[test]
    fn a_particle_card_draws_the_curve_its_row_names() {
        let row = |name: &str| PanelRow::Operator {
            operation: PressedOperation::Template {
                template: PanelTemplate::CurveMapping,
                choice: OperatorChoice::parse_choice(name),
            },
            label: String::new(),
            icon: None,
            enabled: true,
        };
        let content = PropertiesContent {
            curves: vec![(PARTICLE_CLUMP_CURVE.to_owned(), CurveContent::default())],
            ..PropertiesContent::default()
        };
        let drawn = |name: &str| with_card_templates(vec![row(name)], "particles", &content);

        assert!(matches!(drawn(PARTICLE_CLUMP_CURVE).as_slice(), [PanelRow::CurveMapping { .. }]));
        assert!(drawn(PARTICLE_TWIST_CURVE).is_empty());
    }

    #[test]
    fn a_named_subject_wins_over_the_tab() {
        assert!(rows_text("data", "shape_keys", &content_with(&[])).contains("template_id.action.shape_keys.2"));
    }
}
