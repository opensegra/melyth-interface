use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::panels::row_availability::{RowAvailability, row_availability_of, unavailable_reason_of};

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct RowConfirmation {
    pub prompt: String,
    pub message: Option<String>,
    pub action: String,
}

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct OperatorMark {
    pub is_on: bool,
    pub one_of_many: bool,
}

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct RegisteredOperator {
    pub id: String,
    pub category: String,
    pub menu_title: String,
    pub english_menu_title: String,
    pub icon: Option<String>,
    pub title_follows_state: bool,
    pub is_destructive: bool,
    pub confirmation: Option<RowConfirmation>,
    pub can_run: bool,
    pub blocked_reason: Option<String>,
    pub is_on: Option<bool>,
    pub is_chosen: Option<bool>,
}

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct OperatorRowFacts {
    pub operation: Option<String>,
    pub title: String,
    pub category: Option<String>,
    pub is_enabled: bool,
    pub is_destructive: bool,
    pub unavailable_reason: Option<String>,
    pub asks_confirmation: Option<RowConfirmation>,
    pub arrives: Option<String>,
    pub icon: Option<String>,
    pub mark: Option<OperatorMark>,
}

pub const DECLARED_ROW_ARRIVAL: &str = "#157";

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct OperatorMenuRow {
    pub menu: String,
    pub operator: String,
    pub label: String,
    pub owner: String,
}

pub fn declared_rows_of<'rows>(menu: &str, declared: &'rows [OperatorMenuRow]) -> Vec<&'rows OperatorMenuRow> {
    declared.iter().filter(|row| row.menu == menu).collect()
}

pub struct RegisteredOperators<'operators> {
    by_id: std::collections::HashMap<&'operators str, &'operators RegisteredOperator>,
}

impl<'operators> RegisteredOperators<'operators> {
    pub fn of(operators: &'operators [RegisteredOperator]) -> Self {
        let mut by_id = std::collections::HashMap::with_capacity(operators.len());

        for operator in operators {
            by_id.entry(operator.id.as_str()).or_insert(operator);
        }

        Self { by_id }
    }
}

pub fn declared_row_facts_of(row: &OperatorMenuRow, operators: &RegisteredOperators<'_>) -> OperatorRowFacts {
    operator_row_facts_of(&row.label, Some(&row.operator), Some(DECLARED_ROW_ARRIVAL), operators)
}

pub fn registered_operator_of<'operators>(
    operation: Option<&str>,
    operators: &RegisteredOperators<'operators>,
) -> Option<&'operators RegisteredOperator> {
    let operation = operation?;

    operators.by_id.get(operation).copied()
}

pub fn shown_mark_of(operator: &RegisteredOperator) -> Option<OperatorMark> {
    if let Some(is_chosen) = operator.is_chosen {
        return Some(OperatorMark { is_on: is_chosen, one_of_many: true });
    }

    let is_on = operator.is_on?;

    Some(OperatorMark { is_on, one_of_many: false })
}

pub fn row_title_of(row_title: &str, operator: &RegisteredOperator) -> String {
    let follows_the_operator = operator.title_follows_state
        || row_title.contains(" / ")
        || operator.english_menu_title.strip_prefix(row_title).is_some_and(|rest| rest.starts_with(' '));

    if follows_the_operator { operator.menu_title.clone() } else { row_title.to_owned() }
}

pub fn operator_row_facts_of(
    row_title: &str,
    operation: Option<&str>,
    row_arrives: Option<&str>,
    operators: &RegisteredOperators<'_>,
) -> OperatorRowFacts {
    let Some(operation) = operation else {
        return OperatorRowFacts { title: row_title.to_owned(), is_enabled: true, ..OperatorRowFacts::default() };
    };

    let found = registered_operator_of(Some(operation), operators);
    let arrives = found.is_none().then(|| row_arrives.unwrap_or_default().to_owned()).filter(|slice| !slice.is_empty());
    let availability = row_availability_of(
        found.is_some(),
        row_arrives,
        found.is_none_or(|operator| operator.can_run),
        found.and_then(|operator| operator.blocked_reason.as_deref()),
    );
    let title = found.map_or_else(|| row_title.to_owned(), |operator| row_title_of(row_title, operator));
    let is_enabled = availability == RowAvailability::Enabled;

    OperatorRowFacts {
        operation: Some(operation.to_owned()),
        unavailable_reason: unavailable_reason_of(&availability, &title),
        category: found.map(|operator| operator.category.clone()),
        is_destructive: found.is_some_and(|operator| operator.is_destructive),
        asks_confirmation: found.filter(|_| is_enabled).and_then(|operator| operator.confirmation.clone()),
        icon: found.and_then(|operator| operator.icon.clone()),
        mark: found.and_then(shown_mark_of),
        title,
        is_enabled,
        arrives,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::operator_connection::OperatorId;

    fn subdivide() -> RegisteredOperator {
        RegisteredOperator {
            id: OperatorId::MESH_SUBDIVIDE.idname().to_owned(),
            category: "Mesh".to_owned(),
            menu_title: "Subdivide".to_owned(),
            english_menu_title: "Subdivide".to_owned(),
            can_run: true,
            ..RegisteredOperator::default()
        }
    }

    fn delete() -> RegisteredOperator {
        RegisteredOperator {
            id: OperatorId::OBJECT_DELETE.idname().to_owned(),
            category: "Object".to_owned(),
            menu_title: "Delete".to_owned(),
            english_menu_title: "Delete".to_owned(),
            is_destructive: true,
            confirmation: Some(RowConfirmation {
                prompt: "Delete the selected objects?".to_owned(),
                message: None,
                action: "Delete".to_owned(),
            }),
            can_run: true,
            ..RegisteredOperator::default()
        }
    }

    #[test]
    fn a_registered_row_answers_the_operations_id_title_and_category() {
        let facts = operator_row_facts_of(
            "Subdivide",
            Some(OperatorId::MESH_SUBDIVIDE.idname()),
            None,
            &RegisteredOperators::of(&[subdivide()]),
        );

        assert_eq!(facts.operation.as_deref(), Some(OperatorId::MESH_SUBDIVIDE.idname()));
        assert_eq!(facts.title, "Subdivide");
        assert_eq!(facts.category.as_deref(), Some("Mesh"));
        assert!(facts.is_enabled);
        assert_eq!(facts.unavailable_reason, None);
        assert_eq!(facts.arrives, None);
    }

    #[test]
    fn a_destructive_row_answers_the_confirmation_its_operation_records() {
        let facts = operator_row_facts_of(
            "Delete",
            Some(OperatorId::OBJECT_DELETE.idname()),
            None,
            &RegisteredOperators::of(&[delete()]),
        );

        assert!(facts.is_destructive);
        assert_eq!(facts.asks_confirmation.map(|asked| asked.action), Some("Delete".to_owned()));
    }

    #[test]
    fn a_row_that_cannot_run_asks_no_confirmation_and_names_why_not() {
        let blocked = RegisteredOperator {
            can_run: false,
            blocked_reason: Some("Nothing is selected. Select an object first.".to_owned()),
            ..delete()
        };
        let facts = operator_row_facts_of(
            "Delete",
            Some(OperatorId::OBJECT_DELETE.idname()),
            None,
            &RegisteredOperators::of(&[blocked]),
        );

        assert!(!facts.is_enabled);
        assert_eq!(facts.asks_confirmation, None);
        assert_eq!(facts.unavailable_reason.as_deref(), Some("Nothing is selected. Select an object first."));
    }

    #[test]
    fn an_unbuilt_row_keeps_its_own_title_and_names_the_slice_it_arrives_in() {
        let facts = operator_row_facts_of(
            "Bevel",
            Some(OperatorId::MESH_BEVEL.idname()),
            Some("#1799"),
            &RegisteredOperators::of(&[subdivide()]),
        );

        assert_eq!(facts.title, "Bevel");
        assert_eq!(facts.category, None);
        assert!(!facts.is_enabled);
        assert_eq!(facts.arrives.as_deref(), Some("#1799"));
        assert_eq!(facts.unavailable_reason.as_deref(), Some("Bevel: arrives in #1799"));
    }

    #[test]
    fn a_rows_title_gives_way_to_the_operations_own_in_the_three_cases_the_shell_listed() {
        let following = RegisteredOperator { title_follows_state: true, ..subdivide() };
        let longer = RegisteredOperator {
            menu_title: "Subdivide Edges".to_owned(),
            english_menu_title: "Subdivide Edges".to_owned(),
            ..subdivide()
        };

        assert_eq!(row_title_of("Undo", &following), "Subdivide");
        assert_eq!(row_title_of("Subdivide", &longer), "Subdivide Edges");
        assert_eq!(row_title_of("All / Invert", &subdivide()), "Subdivide");
        assert_eq!(row_title_of("Cut Up", &subdivide()), "Cut Up");
    }

    #[test]
    fn a_chosen_row_is_marked_one_of_many_and_a_toggled_row_is_marked_alone() {
        let chosen = RegisteredOperator { is_chosen: Some(true), is_on: Some(false), ..subdivide() };
        let toggled = RegisteredOperator { is_on: Some(true), ..subdivide() };

        assert_eq!(shown_mark_of(&chosen), Some(OperatorMark { is_on: true, one_of_many: true }));
        assert_eq!(shown_mark_of(&toggled), Some(OperatorMark { is_on: true, one_of_many: false }));
        assert_eq!(shown_mark_of(&subdivide()), None);
    }

    #[test]
    fn a_rows_mark_and_icon_come_from_the_operation_it_resolved_to() {
        let marked = RegisteredOperator { is_on: Some(true), icon: Some("MESH_DATA".to_owned()), ..subdivide() };
        let facts = operator_row_facts_of(
            "Subdivide",
            Some(OperatorId::MESH_SUBDIVIDE.idname()),
            None,
            &RegisteredOperators::of(&[marked]),
        );
        let unbuilt = operator_row_facts_of(
            "Bevel",
            Some(OperatorId::MESH_BEVEL.idname()),
            Some("#1799"),
            &RegisteredOperators::of(&[subdivide()]),
        );

        assert_eq!(facts.mark, Some(OperatorMark { is_on: true, one_of_many: false }));
        assert_eq!(facts.icon.as_deref(), Some("MESH_DATA"));
        assert_eq!(unbuilt.mark, None);
        assert_eq!(unbuilt.icon, None);
    }

    fn mirror_pose_row() -> OperatorMenuRow {
        OperatorMenuRow {
            menu: "VIEW3D_MT_pose".to_owned(),
            operator: "pose.mirror_the_pose".to_owned(),
            label: "Mirror Pose".to_owned(),
            owner: "pose_tools".to_owned(),
        }
    }

    #[test]
    fn a_declared_row_joins_the_menu_it_names_and_no_other() {
        let declared = [mirror_pose_row()];

        assert_eq!(declared_rows_of("VIEW3D_MT_pose", &declared).len(), 1);
        assert!(declared_rows_of("VIEW3D_MT_object", &declared).is_empty());
    }

    #[test]
    fn a_declared_row_is_drawn_disabled_until_its_operator_runs() {
        let waiting = declared_row_facts_of(&mirror_pose_row(), &RegisteredOperators::of(&[subdivide()]));

        assert_eq!(waiting.title, "Mirror Pose");
        assert!(!waiting.is_enabled, "R10.15 runs a declared operator, so the row is a dead control before it");
        assert_eq!(waiting.arrives.as_deref(), Some("#157"));
        assert_eq!(waiting.unavailable_reason.as_deref(), Some("Mirror Pose: arrives in #157"));
    }

    #[test]
    fn a_declared_row_goes_live_the_moment_its_operator_is_registered() {
        let registered = RegisteredOperator {
            id: "pose.mirror_the_pose".to_owned(),
            category: "Pose".to_owned(),
            menu_title: "Mirror Pose".to_owned(),
            english_menu_title: "Mirror Pose".to_owned(),
            can_run: true,
            ..RegisteredOperator::default()
        };
        let live = declared_row_facts_of(&mirror_pose_row(), &RegisteredOperators::of(&[registered]));

        assert!(live.is_enabled);
        assert_eq!(live.arrives, None);
        assert_eq!(live.category.as_deref(), Some("Pose"));
    }

    #[test]
    fn a_row_with_no_operation_is_enabled_and_keeps_its_label() {
        let facts = operator_row_facts_of("Transform", None, None, &RegisteredOperators::of(&[subdivide()]));

        assert_eq!(facts.title, "Transform");
        assert_eq!(facts.operation, None);
        assert!(facts.is_enabled);
        assert_eq!(facts.asks_confirmation, None);
    }
}
