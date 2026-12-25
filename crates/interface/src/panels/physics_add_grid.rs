use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use std::collections::HashMap;
use std::sync::LazyLock;

use melyth_interface_draw::layout_tree::PropertyControl;

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::StackKind;
use crate::panels::properties_content::{PhysicsEnableButton, PropertiesContent};
use crate::panels::stack_operator::{StackOperator, StackVerb};
use crate::panels::template_texts::{TemplateText, template_pairs, template_text};

const PHYSICS_ADD_BUTTONS_TABLE: &str = include_str!("../../data/interface/panels/physics_add_buttons.tsv");
const SHOWN_TOGGLE: &str = "1";

fn parse_world_add_operator() -> Option<OperatorId> {
    OperatorId::from_idname(template_text(TemplateText::PhysicsWorldAddOperator))
}

static WORLD_ADD_OPERATOR: LazyLock<Option<OperatorId>> = LazyLock::new(parse_world_add_operator);

pub fn rigid_body_world_button(content: &PropertiesContent) -> Option<Vec<PanelRow>> {
    if content.physics.iter().any(|card| card.kind == template_text(TemplateText::PhysicsWorldCard)) {
        return Some(Vec::new());
    }

    let add = (*WORLD_ADD_OPERATOR)?;

    Some(vec![operator_node(
        PressedOperation::of_operator(add),
        template_text(TemplateText::PhysicsWorldAddLabel),
        template_text(TemplateText::PhysicsWorldAddIcon),
    )])
}

struct EnableButton {
    kind: &'static str,
    label: &'static str,
    add_operator: (OperatorId, Option<ChoiceWord>),
    remove_operator: Option<OperatorId>,
    add_icon: &'static str,
    shows_toggles: bool,
    left_column: bool,
    shown_toggle: Option<(&'static str, &'static str)>,
}

fn parse_enable_button(line: &'static str) -> Option<EnableButton> {
    let fields: Vec<&'static str> = line.split('\t').collect();
    let field = |index: usize| fields.get(index).copied().unwrap_or_default();
    let filled = |index: usize| Some(field(index)).filter(|text| !text.is_empty());

    Some(EnableButton {
        kind: field(0),
        label: field(1),
        add_operator: (OperatorId::from_idname(field(2))?, filled(3).and_then(ChoiceWord::parse_word)),
        remove_operator: filled(4).and_then(OperatorId::from_idname),
        add_icon: field(5),
        shows_toggles: field(6) == SHOWN_TOGGLE,
        left_column: field(7) == template_text(TemplateText::PhysicsLeftColumn),
        shown_toggle: filled(8).zip(filled(9)),
    })
}

static ENABLE_BUTTONS: LazyLock<HashMap<&'static str, EnableButton>> = LazyLock::new(|| {
    PHYSICS_ADD_BUTTONS_TABLE.lines().filter_map(parse_enable_button).map(|button| (button.kind, button)).collect()
});

pub fn physics_add_grid(content: &PropertiesContent) -> Option<Vec<PanelRow>> {
    if content.physics_buttons.is_empty() {
        return None;
    }

    let is_left =
        |shown: &PhysicsEnableButton| ENABLE_BUTTONS.get(shown.kind.as_str()).is_some_and(|button| button.left_column);
    let left: Vec<PanelRow> =
        content.physics_buttons.iter().filter(|shown| is_left(shown)).filter_map(button_row).collect();
    let right: Vec<PanelRow> =
        content.physics_buttons.iter().filter(|shown| !is_left(shown)).filter_map(button_row).collect();

    Some(vec![PanelRow::Row {
        children: vec![
            PanelRow::Column { children: left, aligned: true, heading: None },
            PanelRow::Column { children: right, aligned: true, heading: None },
        ],
        aligned: true,
    }])
}

fn button_row(shown: &PhysicsEnableButton) -> Option<PanelRow> {
    let listed = ENABLE_BUTTONS.get(shown.kind.as_str())?;
    let Some(holder) = shown.holder_path.as_deref() else {
        return Some(operator_node(qualified_operation(listed.add_operator), listed.label, listed.add_icon));
    };

    let remove = remove_operator_of(listed, shown);
    let mut children = vec![operator_node(remove, listed.label, template_text(TemplateText::PhysicsRemoveIcon))];

    if listed.shows_toggles {
        children.extend(
            template_pairs(TemplateText::PhysicsShownToggles)
                .map(|(field, icon)| icon_toggle(&format!("{holder}.{field}"), icon)),
        );
    }
    if let Some((field, icon)) = listed.shown_toggle {
        children.push(icon_toggle(&format!("{holder}.{field}"), icon));
    }

    Some(PanelRow::Row { children, aligned: true })
}

fn remove_operator_of(listed: &EnableButton, shown: &PhysicsEnableButton) -> PressedOperation {
    if let Some(operator) = listed.remove_operator {
        return PressedOperation::of_operator(operator);
    }

    let index = shown.modifier_index.unwrap_or_default();

    PressedOperation::Stack(StackOperator { kind: StackKind::Modifier, verb: StackVerb::Remove, index })
}

fn qualified_operation((operator, word): (OperatorId, Option<ChoiceWord>)) -> PressedOperation {
    PressedOperation::of_choice(operator, word.map_or_else(OperatorChoice::default, OperatorChoice::of_word))
}

fn operator_node(operation: PressedOperation, label: &str, icon: &str) -> PanelRow {
    PanelRow::Operator { operation, label: label.to_owned(), icon: Some(icon.to_owned()), enabled: true }
}

fn icon_toggle(path: &str, icon: &str) -> PanelRow {
    PanelRow::Property {
        field: PanelField::of(path.to_owned()),
        label: String::new(),
        control: PropertyControl::Toggle,
        icon: Some(icon.to_owned()),
        enabled: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content_with(buttons: Vec<PhysicsEnableButton>) -> PropertiesContent {
        PropertiesContent { physics_buttons: buttons, ..PropertiesContent::default() }
    }

    fn button(kind: &str, holder: Option<&str>, index: Option<usize>) -> PhysicsEnableButton {
        PhysicsEnableButton { kind: kind.to_owned(), holder_path: holder.map(str::to_owned), modifier_index: index }
    }

    #[test]
    fn an_empty_object_has_no_grid() {
        assert_eq!(physics_add_grid(&PropertiesContent::default()), None);
    }

    #[test]
    fn the_grid_takes_two_columns_in_the_reference_order() {
        let kinds = [
            "FORCE_FIELD",
            "COLLISION",
            "CLOTH",
            "DYNAMIC_PAINT",
            "SOFT_BODY",
            "FLUID",
            "RIGID_BODY",
            "RIGID_BODY_CONSTRAINT",
        ];
        let content = content_with(kinds.iter().map(|kind| button(kind, None, None)).collect());
        let grid = physics_add_grid(&content).unwrap_or_default();

        let Some(PanelRow::Row { children, .. }) = grid.first() else { panic!("no grid row") };
        let [PanelRow::Column { children: left, .. }, PanelRow::Column { children: right, .. }] = children.as_slice()
        else {
            panic!("no two columns")
        };

        assert_eq!(left.len(), 4);
        assert_eq!(right.len(), 4);
    }

    #[test]
    fn a_light_keeps_its_two_buttons_one_to_each_column() {
        let content =
            content_with(vec![button("FORCE_FIELD", None, None), button("RIGID_BODY_CONSTRAINT", None, None)]);
        let grid = physics_add_grid(&content).unwrap_or_default();

        let Some(PanelRow::Row { children, .. }) = grid.first() else { panic!("no grid row") };
        let [PanelRow::Column { children: left, .. }, PanelRow::Column { children: right, .. }] = children.as_slice()
        else {
            panic!("no two columns")
        };

        assert_eq!(left.len(), 1);
        assert_eq!(right.len(), 1);
    }

    #[test]
    fn a_present_modifier_flips_to_the_remove_form_with_its_toggles() {
        let content = content_with(vec![button("CLOTH", Some("objects[\"Cube\"].modifiers[\"Cloth\"]"), Some(2))]);
        let grid = physics_add_grid(&content).unwrap_or_default();
        let Some(PanelRow::Row { children, .. }) = grid.first() else { panic!("no grid row") };
        let Some(PanelRow::Column { children: left, .. }) = children.first() else { panic!("no column") };
        let Some(PanelRow::Row { children: row, .. }) = left.first() else { panic!("no button row") };

        assert_eq!(row.len(), 3);
        assert!(matches!(&row[0], PanelRow::Operator { operation, icon, .. }
            if operation.control_id() == "properties_stack.modifier.remove.2" && icon.as_deref() == Some("X")));
        assert!(matches!(&row[1], PanelRow::Property { field: path, .. }
            if path == "objects[\"Cube\"].modifiers[\"Cloth\"].show_viewport"));
    }

    #[test]
    fn collision_shows_its_eye_and_never_the_realtime_toggles() {
        let content = content_with(vec![button("COLLISION", Some("objects[\"Cube\"].physics.collision"), Some(0))]);
        let grid = physics_add_grid(&content).unwrap_or_default();
        let Some(PanelRow::Row { children, .. }) = grid.first() else { panic!("no grid row") };
        let Some(PanelRow::Column { children: left, .. }) = children.first() else { panic!("no column") };
        let Some(PanelRow::Row { children: row, .. }) = left.first() else { panic!("no button row") };

        assert_eq!(row.len(), 2);
        assert!(matches!(&row[1], PanelRow::Property { field: path, icon, .. }
            if path == "objects[\"Cube\"].physics.collision.use" && icon.as_deref() == Some("HIDE_OFF")));
    }

    #[test]
    fn the_force_field_keeps_one_toggling_operator() {
        let absent = content_with(vec![button("FORCE_FIELD", None, None)]);
        let present = content_with(vec![button("FORCE_FIELD", Some("objects[\"Cube\"].physics.field"), None)]);
        let identifiers = |content: &PropertiesContent| {
            let grid = physics_add_grid(content).unwrap_or_default();
            let mut found = Vec::new();

            collect_operators(&grid, &mut found);

            found
        };

        assert_eq!(identifiers(&absent), vec![OperatorId::OBJECT_FORCEFIELD_TOGGLE.idname().to_owned()]);
        assert_eq!(identifiers(&present), vec![OperatorId::OBJECT_FORCEFIELD_TOGGLE.idname().to_owned()]);
    }

    #[test]
    fn every_line_of_the_buttons_table_names_an_operator() {
        assert_eq!(ENABLE_BUTTONS.len(), PHYSICS_ADD_BUTTONS_TABLE.lines().count());
        assert_eq!(*WORLD_ADD_OPERATOR, Some(OperatorId::RIGIDBODY_WORLD_ADD));
    }

    fn collect_operators(nodes: &[PanelRow], found: &mut Vec<String>) {
        for node in nodes {
            match node {
                PanelRow::Operator { operation, .. } => found.push(operation.control_id()),
                PanelRow::Row { children, .. } | PanelRow::Column { children, .. } => {
                    collect_operators(children, found)
                }
                _ => {}
            }
        }
    }
}
