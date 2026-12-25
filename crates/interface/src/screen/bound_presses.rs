use std::collections::HashMap;
use std::sync::LazyLock;

use crate::hit_path::pressed_operation::PressedOperation;
use melyth_actions::keymap::bound_operation::BoundOperation;
use melyth_actions::keymap::keymap_binding::BlenderKeymap;
use melyth_actions::keymap::pointer_binding::{PointerBinding, generated_pointer_bindings};

static BOUND_PRESSES: LazyLock<HashMap<BoundOperation, PressedOperation>> = LazyLock::new(parse_bound_presses);

fn parse_bound_presses() -> HashMap<BoundOperation, PressedOperation> {
    let keymap_texts = BlenderKeymap::generated().iter().map(|binding| binding.operation.as_str());
    let pointer_texts = generated_pointer_bindings().iter().map(PointerBinding::operation);

    keymap_texts
        .chain(pointer_texts)
        .filter_map(|text| {
            let bound = BoundOperation::parse_bound_operation(text)?;
            let pressed = PressedOperation::parsed(text)?;

            Some((bound, pressed))
        })
        .collect()
}

pub fn prepare_bound_presses() {
    LazyLock::force(&BOUND_PRESSES);
}

pub fn pressed_operation_of_bound(bound: &BoundOperation) -> Option<PressedOperation> {
    if let Some(pressed) = BOUND_PRESSES.get(bound) {
        return Some(pressed.clone());
    }

    match bound {
        BoundOperation::Operator { operator, choice } => Some(PressedOperation::of_choice(*operator, choice.clone())),
        BoundOperation::Menu { menu } => Some(PressedOperation::Menu { menu: menu.clone() }),
        BoundOperation::AreaType { .. } => PressedOperation::parsed(&bound.text()),
        BoundOperation::Property { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::editor_switch::EditorSwitch;
    use melyth_action_values::operator_connection::choice_words::ChoiceWord;

    #[test]
    fn a_key_bound_to_an_area_type_switches_the_editor() {
        let pressed_of = |editor: ChoiceWord| pressed_operation_of_bound(&BoundOperation::AreaType { editor });

        assert_eq!(
            pressed_of(ChoiceWord::GraphEditor),
            Some(PressedOperation::SwitchEditor(EditorSwitch::GraphEditor))
        );
        assert_eq!(
            pressed_of(ChoiceWord::DopesheetEditor),
            Some(PressedOperation::SwitchEditor(EditorSwitch::DopeSheet))
        );
        assert_eq!(pressed_of(ChoiceWord::ShowGizmo), None);
    }
}
