use melyth_interface_draw::layout_tree::PropertyControl;

use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::PropertiesContent;
use crate::panels::template_texts::{TemplateText, template_text};
use crate::panels::transform_lock_rows::keyframe_decorator;

pub fn with_decorator_columns(nodes: Vec<PanelRow>, content: &PropertiesContent) -> Vec<PanelRow> {
    nodes.into_iter().map(|node| decorated_row(node, content)).collect()
}

fn is_animatable(control: &PropertyControl) -> bool {
    !matches!(
        control,
        PropertyControl::Text
            | PropertyControl::IdPointer { .. }
            | PropertyControl::ColourWheel
            | PropertyControl::PaletteSwatch { .. }
    )
}

fn decorator_of_row(path: &str, control: &PropertyControl, enabled: bool, content: &PropertiesContent) -> PanelRow {
    if !is_animatable(control) {
        let blank = template_text(TemplateText::DecoratorBlankIcon);

        return PanelRow::Label { text: String::new(), icon: Some(blank.to_owned()) };
    }

    keyframe_decorator(path, content.decorator_of(path), enabled)
}

fn decorated_row(node: PanelRow, content: &PropertiesContent) -> PanelRow {
    match node {
        PanelRow::Property { field: path, label, control, icon, enabled } if !label.is_empty() => {
            let decorator = decorator_of_row(&path, &control, enabled, content);
            let row = PanelRow::Property { field: path, label, control, icon, enabled };

            PanelRow::Row { children: vec![row, decorator], aligned: true }
        }
        PanelRow::Shown { condition, children } => {
            PanelRow::Shown { condition, children: with_decorator_columns(children, content) }
        }
        PanelRow::EnabledWhen { condition, children } => {
            PanelRow::EnabledWhen { condition, children: with_decorator_columns(children, content) }
        }
        PanelRow::ActiveWhen { condition, children } => {
            PanelRow::ActiveWhen { condition, children: with_decorator_columns(children, content) }
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use crate::fields::panel_field::PanelField;
    use crate::hit_path::pressed_operation::PressedOperation;
    use melyth_action_values::operator_connection::OperatorId;
    use melyth_interface_draw::layout_tree::PropertyControl;

    use super::*;

    fn number_row(path: &str, label: &str) -> PanelRow {
        PanelRow::Property {
            field: PanelField::of(path.to_owned()),
            label: label.to_owned(),
            control: PropertyControl::Number {
                minimum: 0.0,
                maximum: 1.0,
                step: 0.1,
                precision: 3,
                unit: None,
                soft_range: None,
            },
            icon: None,
            enabled: true,
        }
    }

    #[test]
    fn every_split_row_carries_its_own_decorator_column() {
        let content = PropertiesContent::default();
        let rows = with_decorator_columns(vec![number_row("object.energy", "Power")], &content);

        assert!(
            matches!(rows.as_slice(), [PanelRow::Row { children, aligned: true }] if children.len() == 2),
            "{rows:?}"
        );
    }

    #[test]
    fn a_name_field_and_a_data_block_reference_take_the_reference_s_blank_decorator() {
        let content = PropertiesContent::default();
        let name = PanelRow::Property {
            field: PanelField::of("object.name".to_owned()),
            label: "Name".to_owned(),
            control: PropertyControl::Text,
            icon: None,
            enabled: true,
        };
        let rows = with_decorator_columns(vec![name], &content);
        let blanked = match rows.as_slice() {
            [PanelRow::Row { children, .. }] => matches!(
                children.as_slice(),
                [_, PanelRow::Label { text, icon: Some(icon) }] if text.is_empty() && icon == "BLANK1"
            ),
            _ => false,
        };

        assert!(blanked, "a string is never animatable, so its decorator is a disabled blank: {rows:?}");
    }

    #[test]
    fn a_label_row_and_an_operator_row_take_no_decorator() {
        let content = PropertiesContent::default();
        let plain = vec![
            PanelRow::Label { text: "Nothing to key".to_owned(), icon: None },
            PanelRow::Operator {
                operation: PressedOperation::of_operator(OperatorId::OBJECT_DELETE),
                label: "Delete".to_owned(),
                icon: None,
                enabled: true,
            },
        ];
        let kept = with_decorator_columns(plain.clone(), &content);

        assert_eq!(kept, plain);
    }

    #[test]
    fn a_conditional_row_is_decorated_inside_its_condition() {
        let content = PropertiesContent::default();
        let shown = PanelRow::Shown {
            condition: "object.use_shadow".into(),
            children: vec![number_row("object.shadow_soft_size", "Radius")],
        };
        let rows = with_decorator_columns(vec![shown], &content);
        let decorated = match rows.as_slice() {
            [PanelRow::Shown { children, .. }] => {
                matches!(children.as_slice(), [PanelRow::Row { children, .. }] if children.len() == 2)
            }
            _ => false,
        };

        assert!(decorated, "{rows:?}");
    }
}
