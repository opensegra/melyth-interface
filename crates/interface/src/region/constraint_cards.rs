use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::rigging::constraint_choices::{ConstraintResetKind, ConstraintTargetEdit};
use melyth_actions::object::modifier_actions::modifier_action::ModifierAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::constraint_card_rows::{CARD_OPERATORS, CONSTRAINT_TARGET_OWNER};
use crate::panels::properties_content::{PropertiesContent, StackKind};
use crate::region::cache_file_cards::add_cache_file;
use crate::region::path_key_quoting::quoted;
use crate::region::strip_tab_reading::read_property;

const TARGET_FIELDS: [&str; 3] = ["target", "pole_target", "space_object"];
const HAS_TARGETS_FIELD: &str = "has_targets";
const ARMATURE_CONSTRAINT: &str = "ARMATURE";
const CACHE_CONSTRAINT: &str = "TRANSFORM_CACHE";
const PATH_FIRST_FRAME: i32 = 1;
const PATH_LENGTH: i32 = 100;

fn target_type(engine: &dyn SnapshotReads, pointer: &str) -> Option<String> {
    let Some(PropertyValue::Text(name) | PropertyValue::Choice(name)) = read_property(engine, pointer) else {
        return None;
    };

    match read_property(engine, &format!("objects[\"{}\"].type", quoted(&name)))? {
        PropertyValue::Text(found) | PropertyValue::Choice(found) => Some(found),
        _ => None,
    }
}

pub fn add_constraint_cards(engine: &dyn SnapshotReads, content: &mut PropertiesContent) {
    let entries: Vec<(String, String)> = content
        .object_constraints
        .iter()
        .chain(&content.bone_constraints)
        .map(|entry| (entry.path.clone(), entry.type_identifier.clone()))
        .collect();
    let cached: Vec<(StackKind, usize, String)> = [StackKind::ObjectConstraint, StackKind::BoneConstraint]
        .into_iter()
        .flat_map(|stack| {
            content
                .stack(stack)
                .iter()
                .enumerate()
                .filter(|(_, entry)| entry.type_identifier == CACHE_CONSTRAINT)
                .map(move |(index, entry)| (stack, index, entry.path.clone()))
        })
        .collect();

    for (stack, index, path) in cached {
        add_cache_file(engine, (stack, index, &path), content);
    }

    for (path, type_identifier) in entries {
        for field in TARGET_FIELDS {
            let pointer = format!("{path}.{field}");

            if let Some(found) = target_type(engine, &pointer) {
                content.local_values.push((format!("{pointer}.type"), ShownValue::Choice(found)));
            }
        }

        if type_identifier == ARMATURE_CONSTRAINT {
            let elements: Vec<_> = (0..)
                .map(|index: usize| format!("{path}.targets[{index}]"))
                .take_while(|root| read_property(engine, &format!("{root}.weight")).is_some())
                .map(|root| vec![(CONSTRAINT_TARGET_OWNER.to_owned(), root)])
                .collect();

            content.local_values.push((format!("{path}.{HAS_TARGETS_FIELD}"), ShownValue::Flag(!elements.is_empty())));
            content.repeated_rows.push((path, elements));
        }
    }
}

fn reset_of(operator: OperatorId) -> Option<ConstraintResetKind> {
    match operator {
        OperatorId::CONSTRAINT_CHILDOF_CLEAR_INVERSE => Some(ConstraintResetKind::ClearInverse),
        OperatorId::CONSTRAINT_CHILDOF_SET_INVERSE => Some(ConstraintResetKind::SetInverse),
        OperatorId::CONSTRAINT_LIMITDISTANCE_RESET => Some(ConstraintResetKind::Distance),
        OperatorId::CONSTRAINT_OBJECTSOLVER_CLEAR_INVERSE => Some(ConstraintResetKind::ObjectSolverClearInverse),
        OperatorId::CONSTRAINT_OBJECTSOLVER_SET_INVERSE => Some(ConstraintResetKind::ObjectSolverSetInverse),
        OperatorId::CONSTRAINT_STRETCHTO_RESET => Some(ConstraintResetKind::RestLength),
        _ => None,
    }
}

fn target_edit_of(operator: OperatorId) -> Option<ConstraintTargetEdit> {
    match operator {
        OperatorId::CONSTRAINT_ADD_TARGET => Some(ConstraintTargetEdit::Add),
        OperatorId::CONSTRAINT_REMOVE_TARGET => Some(ConstraintTargetEdit::Remove),
        OperatorId::CONSTRAINT_NORMALIZE_TARGET_WEIGHTS => Some(ConstraintTargetEdit::Normalize),
        _ => None,
    }
}

fn card_action(
    operator: OperatorId,
    (part, bone, constraint): (Option<u64>, Option<String>, String),
    index: u32,
) -> Option<ModifierAction> {
    if let Some(edit) = target_edit_of(operator) {
        return Some(ModifierAction::EditConstraintTargets { part, bone, constraint, edit, index });
    }
    if let Some(reset) = reset_of(operator) {
        return Some(ModifierAction::ResetConstraint { part, bone, constraint, reset });
    }

    match operator {
        OperatorId::CONSTRAINT_DISABLE_KEEP_TRANSFORM => {
            Some(ModifierAction::DisableConstraintKeepTransform { part, bone, constraint })
        }
        OperatorId::CONSTRAINT_FOLLOWPATH_PATH_ANIMATE => Some(ModifierAction::AnimateFollowPath {
            part,
            bone,
            constraint,
            frame_start: PATH_FIRST_FRAME,
            length: PATH_LENGTH,
        }),
        _ => None,
    }
}

pub fn constraint_card_request(
    engine: &dyn SnapshotReads,
    content: &PropertiesContent,
    (operator, choice): (OperatorId, &OperatorChoice),
) -> Option<Action> {
    if !CARD_OPERATORS.contains(&operator) {
        return None;
    }

    let is_on_bone = choice.names(ChoiceWord::ActivePoseBone);
    let kind = if is_on_bone { StackKind::BoneConstraint } else { StackKind::ObjectConstraint };
    let number = choice.number_of(ChoiceWord::Constraints)? as usize;
    let constraint = content.stack(kind).get(number)?.name.clone();
    let part = engine.active_part()?;
    let bone = match kind {
        StackKind::BoneConstraint => Some(engine.object_facts(part)?.armature?.active_bone?.name),
        _ => None,
    };
    let index = choice.number_of(ChoiceWord::Index).unwrap_or_default() as u32;

    card_action(operator, (Some(part.0), bone, constraint), index).map(Action::Modifier)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_card_operator_names_its_constraint() {
        for operator in CARD_OPERATORS {
            let action = card_action(operator, (Some(4), Some("Arm".to_owned()), "Hold".to_owned()), 2);
            let sent = format!("{action:?}");

            assert!(sent.contains("Hold") && sent.contains("Arm"), "{operator:?}: {sent}");
        }
    }

    #[test]
    fn a_targets_button_removes_that_target() {
        let action = card_action(OperatorId::CONSTRAINT_REMOVE_TARGET, (Some(4), None, "Hold".to_owned()), 2);

        assert!(matches!(
            action,
            Some(ModifierAction::EditConstraintTargets { edit: ConstraintTargetEdit::Remove, index: 2, .. })
        ));
    }
}
