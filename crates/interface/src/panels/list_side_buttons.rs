use crate::panels::panel_row::PanelRow;
use crate::panels::template_texts::{TemplateText, template_words};

pub fn is_list_button(node: &PanelRow) -> bool {
    match node {
        PanelRow::Operator { icon: Some(icon), .. } => interface_icon_of(icon).is_some(),
        PanelRow::Separator => true,
        PanelRow::Shown { children, .. } => !children.is_empty() && children.iter().all(is_list_button),
        _ => false,
    }
}

pub fn list_side_column(nodes: &[PanelRow]) -> PanelRow {
    PanelRow::Column { children: nodes.iter().map(icon_only_button).collect(), aligned: true, heading: None }
}

pub fn list_with_side_column(list: PanelRow, buttons: &[PanelRow]) -> PanelRow {
    PanelRow::Row { children: vec![list, list_side_column(buttons)], aligned: false }
}

fn interface_icon_of(icon_name: &str) -> Option<&'static str> {
    template_words(TemplateText::ListSideIcons).find(|side_icon| *side_icon == icon_name)
}

fn icon_only_button(node: &PanelRow) -> PanelRow {
    match node {
        PanelRow::Operator { operation, label, icon: Some(icon), enabled } => match interface_icon_of(icon) {
            Some(interface_icon) => PanelRow::Tooltip {
                text: label.clone(),
                children: vec![PanelRow::Operator {
                    operation: operation.clone(),
                    label: String::new(),
                    icon: Some(interface_icon.to_owned()),
                    enabled: *enabled,
                }],
            },
            None => node.clone(),
        },
        PanelRow::Shown { condition, children } => {
            PanelRow::Shown { condition: condition.clone(), children: children.iter().map(icon_only_button).collect() }
        }
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hit_path::pressed_operation::PressedOperation;
    use melyth_action_values::operator_connection::OperatorId;

    fn button(operator: OperatorId, label: &str, icon: &str) -> PanelRow {
        PanelRow::Operator {
            operation: PressedOperation::of_operator(operator),
            label: label.to_owned(),
            icon: Some(icon.to_owned()),
            enabled: true,
        }
    }

    #[test]
    fn list_buttons_lose_their_text_and_keep_it_as_tooltip() {
        let column = list_side_column(&[
            button(OperatorId::OBJECT_VERTEX_GROUP_ADD, "Add Vertex Group", "ADD"),
            PanelRow::Separator,
            PanelRow::Shown {
                condition: "state in edit".into(),
                children: vec![button(OperatorId::OBJECT_VERTEX_GROUP_MOVE, "Move Vertex Group", "TRIA_UP")],
            },
        ]);
        let text = format!("{column:?}");

        assert!(text.contains("icon: Some(\"ADD\")"));
        assert!(text.contains("icon: Some(\"TRIA_UP\")"));
        assert!(text.contains("Tooltip { text: \"Add Vertex Group\""));
        assert!(!text.contains("label: \"Add Vertex Group\""));
    }

    #[test]
    fn only_icon_buttons_and_separators_join_the_column() {
        assert!(is_list_button(&button(OperatorId::OBJECT_SHAPE_KEY_REMOVE, "Remove Shape Key", "REMOVE")));
        assert!(is_list_button(&PanelRow::Separator));
        assert!(!is_list_button(&button(OperatorId::OBJECT_VERTEX_GROUP_ASSIGN, "Assign", "")));
        assert!(!is_list_button(&PanelRow::Label { text: "Weight".to_owned(), icon: None }));
    }
}
