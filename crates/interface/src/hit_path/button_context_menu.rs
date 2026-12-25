use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::keymap::keymap_binding::KeymapBinding;
use melyth_actions::keymap::keymap_guess::{GuessedSpace, KeymapGuessContext, guessed_keymap_of};
use melyth_actions::keymap_requests::held_keymap::HeldKeymap;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::hit_path::pressed_operation::{OperationChoice, PressedOperation};
use crate::hit_path::shortcut_edit::{
    ASSIGN_SHORTCUT_LABEL, CHANGE_SHORTCUT_LABEL, REMOVE_SHORTCUT_LABEL, SHORTCUT_ICON, ShortcutEdit,
};

const BLANK_ICON: &str = "BLANK1";

fn choice_of(edit: ShortcutEdit, label: &str, icon: &str) -> OperationChoice {
    OperationChoice {
        option: ChoiceOption {
            identifier: edit.control_id(),
            label: label.to_owned(),
            icon: Some(icon.to_owned()),
            tooltip: None,
            arrives: None,
        },
        operation: PressedOperation::Shortcut(edit),
    }
}

fn keyboard_binding_of(bindings: &[KeymapBinding]) -> Option<&KeymapBinding> {
    bindings.iter().find(|binding| !binding.shortcut.key.is_empty() && !binding.shortcut.is_drag)
}

pub fn shortcut_choices(operator: OperatorId, space: GuessedSpace, bindings: &[KeymapBinding]) -> Vec<OperationChoice> {
    if let Some(bound) = keyboard_binding_of(bindings) {
        return vec![
            choice_of(ShortcutEdit::Change { binding: bound.clone() }, CHANGE_SHORTCUT_LABEL, SHORTCUT_ICON),
            choice_of(ShortcutEdit::Remove { binding: bound.clone() }, REMOVE_SHORTCUT_LABEL, BLANK_ICON),
        ];
    }

    let context = KeymapGuessContext { space, context_keymap: None, mode_keymap: None, in_sidebar: false };

    let Some(keymap) = guessed_keymap_of(operator.idname(), &context) else {
        return Vec::new();
    };

    vec![choice_of(ShortcutEdit::Assign { operator, keymap }, ASSIGN_SHORTCUT_LABEL, SHORTCUT_ICON)]
}

pub fn button_context_choices(pressed: Option<&PressedOperation>, space: GuessedSpace) -> Vec<OperationChoice> {
    let Some(operator) = pressed.and_then(PressedOperation::operator) else {
        return Vec::new();
    };

    let bindings = HeldKeymap::read(|keymap| keymap.bindings_for(operator.idname()));

    shortcut_choices(operator, space, &bindings)
}

#[cfg(test)]
mod tests {
    use melyth_actions::keymap::shortcut::{ModifierFlags, Shortcut};

    use super::*;

    fn bound(key: &str) -> KeymapBinding {
        let shortcut = Shortcut::pressed(key, ModifierFlags::NONE);

        KeymapBinding::new("3D View", "view3d.toggle_xray", "view3d", "Toggle X-Ray", shortcut)
    }

    #[test]
    fn an_operator_without_a_key_offers_assign_and_one_with_a_key_offers_change_and_remove() {
        let unbound = shortcut_choices(OperatorId::VIEW3D_TOGGLE_XRAY, GuessedSpace::View3d, &[]);
        let labels: Vec<&str> = unbound.iter().map(|choice| choice.option.label.as_str()).collect();

        assert_eq!(labels, [ASSIGN_SHORTCUT_LABEL]);
        assert_eq!(
            unbound[0].operation,
            PressedOperation::Shortcut(ShortcutEdit::Assign {
                operator: OperatorId::VIEW3D_TOGGLE_XRAY,
                keymap: "3D View".to_owned()
            })
        );

        let bound_rows = shortcut_choices(OperatorId::VIEW3D_TOGGLE_XRAY, GuessedSpace::View3d, &[bound("z")]);
        let labels: Vec<&str> = bound_rows.iter().map(|choice| choice.option.label.as_str()).collect();

        assert_eq!(labels, [CHANGE_SHORTCUT_LABEL, REMOVE_SHORTCUT_LABEL]);
        assert_eq!(bound_rows[1].operation, PressedOperation::Shortcut(ShortcutEdit::Remove { binding: bound("z") }));
    }

    #[test]
    fn a_press_that_runs_no_operator_has_no_shortcut_rows() {
        assert!(button_context_choices(None, GuessedSpace::View3d).is_empty());
        assert!(button_context_choices(Some(&PressedOperation::EditorTypeMenu), GuessedSpace::View3d).is_empty());
    }
}
