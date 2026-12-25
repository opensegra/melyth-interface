use melyth_interface_draw::layout_tree::{LabelAlignment, LabelTone, PropertyControl};

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelRow;

#[derive(Clone, Debug, PartialEq)]
pub struct HeadedChildren {
    pub children: Vec<PanelRow>,
    pub split_heading: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HeadingState {
    Pending,
    InSplitLabel,
    Placed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HeadingTaker {
    SplitLabel,
    NamedSplit,
    StackedAbove,
    BeforeLeaf(LabelAlignment),
}

pub fn headed_children(children: &[PanelRow], heading: &str, property_split: bool) -> HeadedChildren {
    let mut state = HeadingState::Pending;
    let children = with_heading_label(children, heading, property_split, &mut state);
    let split_heading = (state == HeadingState::InSplitLabel).then(|| heading.to_owned());

    HeadedChildren { children, split_heading }
}

pub fn takes_split_heading(control: &PropertyControl, label: &str, icon: Option<&str>) -> bool {
    let is_icon_only = label.is_empty() && icon.is_some();

    matches!(control, PropertyControl::Toggle) && icon.is_none() && !is_icon_only
}

fn heading_label(heading: &str, alignment: LabelAlignment) -> PanelRow {
    PanelRow::StyledLabel { text: heading.to_owned(), icon: None, alignment, tone: LabelTone::Normal }
}

fn taker_of(node: &PanelRow, property_split: bool) -> Option<HeadingTaker> {
    match node {
        PanelRow::Property { label, control, icon, .. } if property_split => {
            if takes_split_heading(control, label, icon.as_deref()) {
                return Some(HeadingTaker::SplitLabel);
            }

            Some(if label.is_empty() { HeadingTaker::StackedAbove } else { HeadingTaker::NamedSplit })
        }
        PanelRow::Property { .. } => Some(HeadingTaker::BeforeLeaf(LabelAlignment::Left)),
        PanelRow::Operator { operation: PressedOperation::Menu { .. } | PressedOperation::Popover { .. }, .. } => {
            Some(HeadingTaker::BeforeLeaf(LabelAlignment::Right))
        }
        _ => None,
    }
}

fn with_heading_label(
    nodes: &[PanelRow],
    heading: &str,
    property_split: bool,
    state: &mut HeadingState,
) -> Vec<PanelRow> {
    let mut placed = Vec::with_capacity(nodes.len() + 1);

    for node in nodes {
        if *state != HeadingState::Pending {
            placed.push(node.clone());
            continue;
        }

        match taker_of(node, property_split) {
            Some(HeadingTaker::SplitLabel) => {
                *state = HeadingState::InSplitLabel;
                placed.push(node.clone());
            }
            Some(HeadingTaker::NamedSplit) => placed.push(node.clone()),
            Some(HeadingTaker::StackedAbove) => {
                *state = HeadingState::Placed;
                placed.push(PanelRow::Column {
                    children: vec![heading_label(heading, LabelAlignment::Left), node.clone()],
                    aligned: true,
                    heading: None,
                });
            }
            Some(HeadingTaker::BeforeLeaf(alignment)) => {
                *state = HeadingState::Placed;
                placed.push(heading_label(heading, alignment));
                placed.push(node.clone());
            }
            None => placed.push(with_inner_heading(node, heading, property_split, state)),
        }
    }

    placed
}

fn with_inner_heading(node: &PanelRow, heading: &str, property_split: bool, state: &mut HeadingState) -> PanelRow {
    let mut inner = |children: &[PanelRow], split: bool| with_heading_label(children, heading, split, state);

    match node {
        PanelRow::Row { children, aligned } => {
            PanelRow::Row { children: inner(children, property_split), aligned: *aligned }
        }
        PanelRow::Column { children, aligned, heading: None } => {
            PanelRow::Column { children: inner(children, property_split), aligned: *aligned, heading: None }
        }
        PanelRow::Split { factor, children } => PanelRow::Split { factor: *factor, children: inner(children, false) },
        PanelRow::Boxed { children } => PanelRow::Boxed { children: inner(children, property_split) },
        PanelRow::Shown { condition, children } => {
            PanelRow::Shown { condition: condition.clone(), children: inner(children, property_split) }
        }
        PanelRow::Tooltip { text, children } => {
            PanelRow::Tooltip { text: text.clone(), children: inner(children, property_split) }
        }
        PanelRow::ActiveWhen { condition, children } => {
            PanelRow::ActiveWhen { condition: condition.clone(), children: inner(children, property_split) }
        }
        PanelRow::EnabledWhen { condition, children } => {
            PanelRow::EnabledWhen { condition: condition.clone(), children: inner(children, property_split) }
        }
        PanelRow::Inactive { children } => PanelRow::Inactive { children: inner(children, property_split) },
        PanelRow::Pulldown { children } => PanelRow::Pulldown { children: inner(children, property_split) },
        PanelRow::Indented { levels, children } => {
            PanelRow::Indented { levels: *levels, children: inner(children, property_split) }
        }
        PanelRow::Bar { children } => PanelRow::Bar { children: inner(children, property_split) },
        PanelRow::Presented { look, children } => {
            PanelRow::Presented { look: *look, children: inner(children, property_split) }
        }
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::fields::panel_field::PanelField;

    fn property(label: &str, control: PropertyControl) -> PanelRow {
        PanelRow::Property {
            field: PanelField::of(format!("owner.{label}")),
            label: label.to_owned(),
            control,
            icon: None,
            enabled: true,
        }
    }

    fn label_text(node: &PanelRow) -> Option<(&str, LabelAlignment)> {
        match node {
            PanelRow::StyledLabel { text, alignment, .. } => Some((text.as_str(), *alignment)),
            _ => None,
        }
    }

    #[test]
    fn a_split_checkbox_keeps_the_heading_for_its_label_column() {
        let headed = headed_children(&[property("", PropertyControl::Toggle)], "Mirror", true);

        assert_eq!(headed.split_heading.as_deref(), Some("Mirror"));
        assert_eq!(headed.children.len(), 1);
    }

    #[test]
    fn a_named_split_property_passes_the_heading_to_the_next_item() {
        let headed = headed_children(
            &[property("Size", PropertyControl::Text), property("", PropertyControl::Toggle)],
            "Columns",
            true,
        );

        assert_eq!(headed.split_heading.as_deref(), Some("Columns"));
        assert_eq!(headed.children.len(), 2);
    }

    #[test]
    fn an_unnamed_split_value_gets_the_heading_stacked_above_it() {
        let headed = headed_children(&[property("", PropertyControl::Text)], "Source", true);

        assert_eq!(headed.split_heading, None);
        let [PanelRow::Column { children, aligned: true, .. }] = headed.children.as_slice() else {
            panic!("not one aligned column: {:?}", headed.children)
        };

        assert_eq!(label_text(&children[0]), Some(("Source", LabelAlignment::Left)));
    }

    #[test]
    fn outside_a_split_the_heading_is_a_label_item_before_the_first_property() {
        let rows = [
            PanelRow::Row { children: vec![property("Size", PropertyControl::Toggle)], aligned: true },
            property("Date", PropertyControl::Toggle),
        ];
        let headed = headed_children(&rows, "Columns", false);

        assert_eq!(headed.split_heading, None);
        let PanelRow::Row { children, .. } = &headed.children[0] else { panic!("not a row") };

        assert_eq!(label_text(&children[0]), Some(("Columns", LabelAlignment::Left)));
        assert_eq!(headed.children.len(), 2);
    }

    #[test]
    fn a_menu_takes_the_heading_as_a_right_aligned_label() {
        let menu = PanelRow::Operator {
            operation: PressedOperation::Menu { menu: "VIEW3D_MT_view".to_owned() },
            label: "View".to_owned(),
            icon: None,
            enabled: true,
        };
        let headed = headed_children(&[menu], "Show", true);

        assert_eq!(label_text(&headed.children[0]), Some(("Show", LabelAlignment::Right)));
    }
}
