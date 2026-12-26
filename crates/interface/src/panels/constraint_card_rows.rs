use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::modifier_widget_nodes::ModifierWidgetSite;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::{ElementRoots, PropertiesContent, StackEntry, StackKind};
use crate::panels::repeated_rows::choose_operators;
use crate::panels::rooted_rows::{root_conditions, rooted_nodes, rooted_path};
use crate::panels::shown_condition::Condition;

pub const CONSTRAINT_TARGET_OWNER: &str = "ConstraintTargetBone";
const CONSTRAINT_OWNER_ENDING: &str = "Constraint";

pub const CARD_OPERATORS: [OperatorId; 11] = [
    OperatorId::CONSTRAINT_ADD_TARGET,
    OperatorId::CONSTRAINT_CHILDOF_CLEAR_INVERSE,
    OperatorId::CONSTRAINT_CHILDOF_SET_INVERSE,
    OperatorId::CONSTRAINT_DISABLE_KEEP_TRANSFORM,
    OperatorId::CONSTRAINT_FOLLOWPATH_PATH_ANIMATE,
    OperatorId::CONSTRAINT_LIMITDISTANCE_RESET,
    OperatorId::CONSTRAINT_NORMALIZE_TARGET_WEIGHTS,
    OperatorId::CONSTRAINT_OBJECTSOLVER_CLEAR_INVERSE,
    OperatorId::CONSTRAINT_OBJECTSOLVER_SET_INVERSE,
    OperatorId::CONSTRAINT_REMOVE_TARGET,
    OperatorId::CONSTRAINT_STRETCHTO_RESET,
];

type ConstraintCard<'card> = (StackKind, &'card StackEntry, usize);

fn owner_of(path: &str) -> Option<&str> {
    path.split_once('.').map(|(owner, _)| owner)
}

fn element_root<'roots>(element: Option<&'roots ElementRoots>, owner: &str) -> Option<&'roots str> {
    element?.iter().find(|(listed, _)| listed == owner).map(|(_, root)| root.as_str())
}

fn field_path(path: &str, entry: &StackEntry, element: Option<&ElementRoots>) -> Option<String> {
    let root = element_root(element, owner_of(path)?).unwrap_or(&entry.path);

    Some(rooted_path(path, root))
}

fn read_path(
    path: &str,
    (kind, entry, _): ConstraintCard<'_>,
    element: Option<&ElementRoots>,
    content: &PropertiesContent,
) -> Option<String> {
    let owner = owner_of(path)?;

    if owner.ends_with(CONSTRAINT_OWNER_ENDING) {
        return Some(rooted_path(path, &entry.path));
    }

    element_root(element, owner).or_else(|| content.root_of(kind.id(), owner)).map(|root| rooted_path(path, root))
}

fn card_choice((kind, _, index): ConstraintCard<'_>, element: Option<usize>) -> OperatorChoice {
    let mut parts = vec![ChoicePart::Number { word: ChoiceWord::Constraints, number: index as f64 }];

    if kind == StackKind::BoneConstraint {
        parts.push(ChoicePart::Word(ChoiceWord::ActivePoseBone));
    }
    if let Some(element) = element {
        parts.push(ChoicePart::Number { word: ChoiceWord::Index, number: element as f64 });
    }

    OperatorChoice::of_parts(parts)
}

pub fn card_condition(condition: &Condition, card: ConstraintCard<'_>, content: &PropertiesContent) -> Condition {
    condition.rooted(&|path| read_path(path, card, None, content))
}

fn element_rows(
    rows: &[PanelRow],
    card: ConstraintCard<'_>,
    element: Option<(usize, &ElementRoots)>,
    content: &PropertiesContent,
) -> Vec<PanelRow> {
    let roots = element.map(|(_, roots)| roots);
    let choice = card_choice(card, element.map(|(number, _)| number));
    let mut drawn = rooted_nodes(rows, &|path| field_path(path, card.1, roots));

    root_conditions(&mut drawn, &|path| read_path(path, card, roots, content));
    choose_operators(&mut drawn, &|operator| CARD_OPERATORS.contains(&operator).then(|| choice.clone()));

    drawn.into_iter().filter_map(|row| with_cache_file(row, card, content)).collect()
}

fn with_cache_file(
    row: PanelRow,
    (stack, entry, index): ConstraintCard<'_>,
    content: &PropertiesContent,
) -> Option<PanelRow> {
    let PanelRow::Operator { operation: PressedOperation::Template { template, .. }, .. } = &row else {
        return Some(row);
    };
    let site = ModifierWidgetSite { root: &entry.path, stack, index, content };

    match template {
        PanelTemplate::CacheFile => Some(site.cache_file_nodes()),
        PanelTemplate::CacheFileTimeSettings => site.cache_time_nodes(),
        PanelTemplate::CacheFileVelocity => site.cache_velocity_nodes(),
        PanelTemplate::CacheFileLayers => site.cache_layer_nodes(),
        _ => Some(row),
    }
}

fn is_target_row(row: &PanelRow) -> bool {
    row.property_path().and_then(owner_of) == Some(CONSTRAINT_TARGET_OWNER)
        || row.child_rows().iter().any(is_target_row)
}

pub fn card_rows(rows: &[PanelRow], card: ConstraintCard<'_>, content: &PropertiesContent) -> Vec<PanelRow> {
    if !rows.iter().any(is_target_row) {
        return element_rows(rows, card, None, content);
    }

    content
        .elements_of(&card.1.path)
        .iter()
        .enumerate()
        .flat_map(|element| element_rows(rows, card, Some(element), content))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::stack_panels::stack_panels;

    const PATH: &str = "objects[\"Cube\"].constraints[\"Hold\"]";

    fn drawn(kind: &str, owner: &str, targets: usize) -> String {
        let entry = StackEntry {
            name: "Hold".to_owned(),
            type_identifier: kind.to_owned(),
            struct_name: owner.to_owned(),
            path: PATH.to_owned(),
        };
        let elements = (0..targets)
            .map(|index| vec![(CONSTRAINT_TARGET_OWNER.to_owned(), format!("{PATH}.targets[{index}]"))])
            .collect();
        let content = PropertiesContent {
            object_constraints: vec![entry],
            repeated_rows: vec![(PATH.to_owned(), elements)],
            ..PropertiesContent::default()
        };

        format!("{:?}", stack_panels(StackKind::ObjectConstraint, &content, "constraints")).replace('\\', "")
    }

    #[test]
    fn a_cards_conditions_read_the_cards_own_constraint() {
        let card = drawn("SHRINKWRAP", "ShrinkwrapConstraint", 0);

        assert!(card.contains(&format!("compared_path: \"{PATH}.shrinkwrap_type\"")));
        assert!(!card.contains("compared_path: \"ShrinkwrapConstraint."));
        assert!(!card.contains("compared_path: \"Constraint."));
    }

    #[test]
    fn a_targets_type_is_read_from_the_target() {
        let card = drawn("COPY_LOCATION", "CopyLocationConstraint", 0);

        assert!(card.contains(&format!("compared_path: \"{PATH}.target.type\"")));
        assert!(!card.contains("compared_path: \"Object.type\""));
    }

    #[test]
    fn an_armature_constraint_has_a_box_for_each_target_bone() {
        let card = drawn("ARMATURE", "ArmatureConstraint", 2);

        assert!(card.contains(&format!("{PATH}.targets[0].weight")));
        assert!(card.contains(&format!("{PATH}.targets[1].weight")));
        assert!(!drawn("ARMATURE", "ArmatureConstraint", 0).contains(".weight"));
    }

    #[test]
    fn a_transform_cache_card_shows_its_file_and_scale() {
        let entry = StackEntry {
            name: "Hold".to_owned(),
            type_identifier: "TRANSFORM_CACHE".to_owned(),
            struct_name: "TransformCacheConstraint".to_owned(),
            path: PATH.to_owned(),
        };
        let mut content = PropertiesContent { object_constraints: vec![entry], ..PropertiesContent::default() };
        let empty = format!("{:?}", stack_panels(StackKind::ObjectConstraint, &content, "constraints"));

        assert!(empty.contains("FileOpen") && !empty.contains("cache_files["));

        content.panel_roots.push(("constraint.0.cache_file".to_owned(), "cache_files[\"Path\"]".to_owned()));

        let filled = format!("{:?}", stack_panels(StackKind::ObjectConstraint, &content, "constraints"));

        for field in ["filepath", "scale", "override_frame", "velocity_name"] {
            assert!(filled.contains(&format!("].{field}")), "{field}");
        }
    }

    #[test]
    fn a_cards_button_names_its_constraint_and_its_target() {
        let entry = StackEntry {
            name: "Hold".to_owned(),
            type_identifier: "ARMATURE".to_owned(),
            struct_name: "ArmatureConstraint".to_owned(),
            path: PATH.to_owned(),
        };
        let choice = card_choice((StackKind::BoneConstraint, &entry, 3), Some(1));

        assert_eq!(choice.number_of(ChoiceWord::Constraints), Some(3.0));
        assert_eq!(choice.number_of(ChoiceWord::Index), Some(1.0));
        assert!(choice.names(ChoiceWord::ActivePoseBone));
    }
}
