use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_interface_draw::layout_tree::{LabelAlignment, LabelTone, PropertyControl};

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::custom_property_content::{CustomPropertiesContent, CustomPropertyContent, CustomPropertyShape};
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::PropertiesContent;
use crate::panels::template_widgets::icon_only_operator;

const NAME_COLUMN_FACTOR: f32 = 0.4;
const EDIT_TITLE: &str = "Edit Property";
const REMOVE_TITLE: &str = "Remove Property";
const EDIT_ICON: &str = "PREFERENCES";
const REMOVE_ICON: &str = "X";
const VALUE_EDIT_LABEL: &str = "Edit Value";

pub fn choice_of_path(path: &str) -> OperatorChoice {
    OperatorChoice::of_parts(vec![ChoicePart::Text(path.to_owned())])
}

pub fn path_of_choice(choice: &OperatorChoice) -> Option<&str> {
    match choice.parts() {
        [ChoicePart::Text(path)] => Some(path),
        _ => None,
    }
}

fn shown_properties<'content>(
    row: &PanelRow,
    content: &'content PropertiesContent,
) -> Option<&'content CustomPropertiesContent> {
    let PanelRow::Operator {
        operation: PressedOperation::Operator { operator: OperatorId::WM_PROPERTIES_ADD, choice },
        ..
    } = row
    else {
        return None;
    };

    content.custom_properties.iter().find(|found| OperatorChoice::parse_choice(found.member) == *choice)
}

fn value_field(path: &str, label: String, control: PropertyControl) -> PanelRow {
    PanelRow::Property { field: PanelField::of(path.to_owned()), label, control, icon: None, enabled: true }
}

fn value_row(property: &CustomPropertyContent) -> PanelRow {
    match &property.shape {
        CustomPropertyShape::Single(control) => value_field(&property.path, String::new(), control.clone()),
        CustomPropertyShape::Flags(paths) => PanelRow::Row {
            children: paths
                .iter()
                .enumerate()
                .map(|(index, path)| value_field(path, index.to_string(), PropertyControl::Toggle))
                .collect(),
            aligned: true,
        },
        CustomPropertyShape::EditedText => PanelRow::Operator {
            operation: PressedOperation::Operator {
                operator: OperatorId::WM_PROPERTIES_EDIT_VALUE,
                choice: choice_of_path(&property.path),
            },
            label: VALUE_EDIT_LABEL.to_owned(),
            icon: None,
            enabled: true,
        },
    }
}

fn property_row(property: &CustomPropertyContent) -> PanelRow {
    let button = |operator, title, icon| {
        icon_only_operator(PressedOperation::of_choice(operator, choice_of_path(&property.path)), title, icon)
    };
    let name = PanelRow::StyledLabel {
        text: property.name.clone(),
        icon: None,
        alignment: LabelAlignment::Right,
        tone: LabelTone::Normal,
    };
    let edited = vec![
        value_row(property),
        button(OperatorId::WM_PROPERTIES_EDIT, EDIT_TITLE, EDIT_ICON),
        button(OperatorId::WM_PROPERTIES_REMOVE, REMOVE_TITLE, REMOVE_ICON),
    ];

    PanelRow::Split {
        factor: NAME_COLUMN_FACTOR,
        children: vec![name, PanelRow::Row { children: edited, aligned: true }],
    }
}

fn owned_rows(add: &PanelRow, shown: &CustomPropertiesContent) -> Vec<PanelRow> {
    let PanelRow::Operator { label, icon, enabled, .. } = add else { return Vec::new() };

    let new_button = PanelRow::Operator {
        operation: PressedOperation::of_choice(OperatorId::WM_PROPERTIES_ADD, choice_of_path(&shown.owner)),
        label: label.clone(),
        icon: icon.clone(),
        enabled: *enabled,
    };

    [new_button, PanelRow::Separator].into_iter().chain(shown.properties.iter().map(property_row)).collect()
}

fn expanded_rows(rows: Vec<PanelRow>, content: &PropertiesContent) -> Vec<PanelRow> {
    let mut expanded = Vec::with_capacity(rows.len());

    for row in rows {
        if let Some(shown) = shown_properties(&row, content) {
            expanded.extend(owned_rows(&row, shown));

            continue;
        }

        match row {
            PanelRow::Row { children, .. }
                if children.iter().any(|child| shown_properties(child, content).is_some()) =>
            {
                expanded.extend(expanded_rows(children, content));
            }
            PanelRow::Shown { condition, children } => {
                expanded.push(PanelRow::Shown { condition, children: expanded_rows(children, content) });
            }
            other => expanded.push(other),
        }
    }

    expanded
}

pub fn with_custom_property_rows(panels: Vec<PanelDefinition>, content: &PropertiesContent) -> Vec<PanelDefinition> {
    if content.custom_properties.is_empty() {
        return panels;
    }

    panels.into_iter().map(|panel| PanelDefinition { body: expanded_rows(panel.body, content), ..panel }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add_button(member: &str) -> PanelRow {
        PanelRow::Operator {
            operation: PressedOperation::of_choice(OperatorId::WM_PROPERTIES_ADD, OperatorChoice::parse_choice(member)),
            label: "New".to_owned(),
            icon: None,
            enabled: true,
        }
    }

    fn content_of_scene() -> PropertiesContent {
        PropertiesContent {
            custom_properties: vec![CustomPropertiesContent {
                member: "scene",
                owner: "custom_property.scene.1".to_owned(),
                properties: vec![CustomPropertyContent {
                    path: "custom_property.scene.1:fade".to_owned(),
                    name: "fade".to_owned(),
                    shape: CustomPropertyShape::Single(PropertyControl::Toggle),
                }],
            }],
            ..PropertiesContent::default()
        }
    }

    #[test]
    fn the_new_button_names_its_owner_and_each_property_gets_a_row() {
        let rows = expanded_rows(vec![add_button("scene")], &content_of_scene());

        assert_eq!(rows.len(), 3);
        assert!(matches!(
            &rows[0],
            PanelRow::Operator { operation: PressedOperation::Operator { choice, .. }, .. }
                if path_of_choice(choice) == Some("custom_property.scene.1")
        ));
        assert!(matches!(&rows[2], PanelRow::Split { children, .. } if children.len() == 2));
    }

    #[test]
    fn a_button_of_another_owner_stays_as_it_is() {
        let rows = vec![add_button("workspace")];

        assert_eq!(expanded_rows(rows.clone(), &content_of_scene()), rows);
    }
}
