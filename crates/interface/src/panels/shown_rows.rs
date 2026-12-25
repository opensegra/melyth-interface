use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::shown_condition::{Condition, is_condition_met};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShownRowRule {
    pub shown_when: Option<Condition>,
    pub operation: Option<String>,
    pub is_separator: bool,
}

pub fn row_rules_of(nodes: &[PanelRow]) -> Vec<ShownRowRule> {
    nodes.iter().map(row_rule_of).collect()
}

fn row_rule_of(node: &PanelRow) -> ShownRowRule {
    let shown_when = match node {
        PanelRow::Shown { condition, .. } => Some(condition.clone()),
        _ => None,
    };

    let is_separator = matches!(node, PanelRow::Separator);

    ShownRowRule { shown_when, operation: first_operation_of(node), is_separator }
}

fn first_operation_of(node: &PanelRow) -> Option<String> {
    match node {
        PanelRow::Operator { operation, .. } => Some(operation.control_id()),
        _ => node.child_rows().iter().find_map(first_operation_of),
    }
}

pub fn shown_rows_of(
    rules: &[ShownRowRule],
    states: &PanelStateContext,
    values: &HashMap<String, ShownValue>,
    hidden_operations: &[String],
) -> Vec<usize> {
    let mut shown: Vec<usize> = Vec::new();
    let mut follows_separator = true;

    for (index, rule) in rules.iter().enumerate() {
        if !rule_holds(rule, states, values, hidden_operations) {
            continue;
        }

        if rule.is_separator && follows_separator {
            continue;
        }

        follows_separator = rule.is_separator;

        shown.push(index);
    }

    while shown.last().and_then(|index| rules.get(*index)).is_some_and(|rule| rule.is_separator) {
        shown.pop();
    }

    shown
}

fn rule_holds(
    rule: &ShownRowRule,
    states: &PanelStateContext,
    values: &HashMap<String, ShownValue>,
    hidden_operations: &[String],
) -> bool {
    let is_hidden =
        rule.operation.as_deref().is_some_and(|operation| hidden_operations.iter().any(|hidden| hidden == operation));

    if is_hidden {
        return false;
    }

    let Some(condition) = rule.shown_when.as_ref() else { return true };

    is_condition_met(condition, values, states)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hit_path::pressed_operation::PressedOperation;
    use melyth_action_values::operator_connection::OperatorId;

    fn separator() -> ShownRowRule {
        ShownRowRule { shown_when: None, operation: None, is_separator: true }
    }

    fn operation(id: &str, shown_when: Option<&str>) -> ShownRowRule {
        ShownRowRule {
            shown_when: shown_when.map(Condition::from),
            operation: Some(id.to_owned()),
            is_separator: false,
        }
    }

    #[test]
    fn a_leading_separator_and_a_doubled_separator_are_dropped_as_the_reference_drops_them() {
        let states = PanelStateContext::of_recorded("object=mesh", &[], &[], None);
        let rules = vec![
            separator(),
            operation(OperatorId::MESH_SUBDIVIDE.idname(), None),
            separator(),
            separator(),
            operation(OperatorId::MESH_FLIP_NORMALS.idname(), None),
        ];

        assert_eq!(shown_rows_of(&rules, &states, &HashMap::new(), &[]), vec![1, 2, 4]);
    }

    #[test]
    fn a_separator_left_trailing_by_a_hidden_row_is_dropped() {
        let states = PanelStateContext::of_recorded("object=mesh", &[], &[], None);
        let rules = vec![
            operation(OperatorId::MESH_SUBDIVIDE.idname(), None),
            separator(),
            operation(OperatorId::SCREEN_REGION_QUADVIEW.idname(), None),
        ];
        let hidden = vec![OperatorId::SCREEN_REGION_QUADVIEW.idname().to_owned()];

        assert_eq!(shown_rows_of(&rules, &states, &HashMap::new(), &hidden), vec![0]);
    }

    #[test]
    fn a_row_shown_in_one_state_is_dropped_in_another() {
        let mesh = PanelStateContext::of_recorded("object=mesh", &[], &[], None);
        let camera = PanelStateContext::of_recorded("object=camera", &[], &[], None);
        let rules = vec![
            operation(OperatorId::MESH_SUBDIVIDE.idname(), Some("state in objectMesh")),
            operation(OperatorId::OBJECT_TRANSFORM_APPLY.idname(), None),
        ];

        assert_eq!(shown_rows_of(&rules, &mesh, &HashMap::new(), &[]), vec![0, 1]);
        assert_eq!(shown_rows_of(&rules, &camera, &HashMap::new(), &[]), vec![1]);
    }

    #[test]
    fn a_clause_no_value_answers_leaves_its_row_shown_and_a_read_value_decides_it() {
        let states = PanelStateContext::of_recorded("object=mesh", &[], &[], None);
        let rules = vec![operation(OperatorId::RENDER_RENDER.idname(), Some("scene.render.engine == \"CYCLES\""))];
        let eevee = HashMap::from([("scene.render.engine".to_owned(), ShownValue::Choice("BLENDER_EEVEE".to_owned()))]);
        let cycles = HashMap::from([("scene.render.engine".to_owned(), ShownValue::Choice("CYCLES".to_owned()))]);

        assert_eq!(shown_rows_of(&rules, &states, &HashMap::new(), &[]), vec![0]);
        assert_eq!(shown_rows_of(&rules, &states, &cycles, &[]), vec![0]);
        assert_eq!(shown_rows_of(&rules, &states, &eevee, &[]), Vec::<usize>::new());
    }

    #[test]
    fn a_rows_operation_is_read_from_inside_its_wrapping_nodes() {
        let nodes = vec![
            PanelRow::Separator,
            PanelRow::Shown {
                condition: "state in objectMesh".into(),
                children: vec![PanelRow::Row {
                    children: vec![PanelRow::Operator {
                        operation: PressedOperation::of_operator(OperatorId::MESH_SUBDIVIDE),
                        label: "Subdivide".to_owned(),
                        icon: None,
                        enabled: true,
                    }],
                    aligned: false,
                }],
            },
        ];
        let rules = row_rules_of(&nodes);

        assert!(rules[0].is_separator);
        assert_eq!(rules[1].operation.as_deref(), Some(OperatorId::MESH_SUBDIVIDE.idname()));
        assert_eq!(rules[1].shown_when.as_ref().map(Condition::source), Some("state in objectMesh"));
    }
}
