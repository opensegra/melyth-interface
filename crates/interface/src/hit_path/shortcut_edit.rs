use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::keymap::keymap_binding::{BlenderKeymap, KeymapBinding, KeymapClash};
use melyth_actions::keymap::shortcut::Shortcut;
use melyth_actions::keymap_requests::held_keymap::HeldKeymap;
use melyth_actions::operator_names::name_of;
use melyth_foundation::preference_defaults::PreferenceDefaults;

pub const ASSIGN_SHORTCUT_LABEL: &str = "Assign Shortcut...";
pub const CHANGE_SHORTCUT_LABEL: &str = "Change Shortcut...";
pub const REMOVE_SHORTCUT_LABEL: &str = "Remove Shortcut";
pub const SHORTCUT_ICON: &str = "HAND";
pub const PRESS_A_KEY_LABEL: &str = "Press a key";

const ASSIGN_SHORTCUT_ROW: &str = "button.assign_shortcut";
const CHANGE_SHORTCUT_ROW: &str = "button.change_shortcut";
const REMOVE_SHORTCUT_ROW: &str = "button.remove_shortcut";
const ROW_SEPARATOR: char = '|';

#[derive(Clone, Debug, PartialEq)]
pub enum ShortcutEdit {
    Assign { operator: OperatorId, keymap: String },
    Change { binding: KeymapBinding },
    Remove { binding: KeymapBinding },
}

impl ShortcutEdit {
    pub fn control_id(&self) -> String {
        match self {
            ShortcutEdit::Assign { operator, keymap } => {
                format!("{ASSIGN_SHORTCUT_ROW}{ROW_SEPARATOR}{keymap}{ROW_SEPARATOR}{}", operator.idname())
            }
            ShortcutEdit::Change { binding } => {
                format!("{CHANGE_SHORTCUT_ROW}{ROW_SEPARATOR}{}{ROW_SEPARATOR}{}", binding.keymap, binding.operation)
            }
            ShortcutEdit::Remove { binding } => {
                format!("{REMOVE_SHORTCUT_ROW}{ROW_SEPARATOR}{}{ROW_SEPARATOR}{}", binding.keymap, binding.operation)
            }
        }
    }

    pub fn waits_for_a_key(&self) -> bool {
        !matches!(self, ShortcutEdit::Remove { .. })
    }

    pub fn key_prompt_lines(&self) -> [&'static str; 2] {
        let title = match self {
            ShortcutEdit::Assign { .. } => ASSIGN_SHORTCUT_LABEL,
            ShortcutEdit::Change { .. } | ShortcutEdit::Remove { .. } => CHANGE_SHORTCUT_LABEL,
        };

        [title, PRESS_A_KEY_LABEL]
    }

    pub fn applied_to(&self, keymap: &mut BlenderKeymap, pressed: Shortcut) -> Result<(), KeymapClash> {
        match self {
            ShortcutEdit::Assign { operator, keymap: keymap_name } => {
                let idname = operator.idname();
                let title = name_of(idname).unwrap_or(idname);

                keymap.add(idname, title, keymap_name, pressed)
            }
            ShortcutEdit::Change { binding } if keymap.is_added(binding) => {
                keymap.add(&binding.operation, &binding.title, &binding.keymap, pressed)
            }
            ShortcutEdit::Change { binding } => keymap.rebind(binding, pressed),
            ShortcutEdit::Remove { binding } => {
                keymap.remove(binding);

                Ok(())
            }
        }
    }

    pub fn applied(&self, pressed: Shortcut) -> Result<PreferenceDefaults, KeymapClash> {
        let mut outcome = Ok(());
        let changed = HeldKeymap::change_overrides(|held| outcome = self.applied_to(held, pressed));

        outcome.map(|()| changed)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use melyth_actions::keymap::keymap_binding::KeymapChoices;
    use melyth_actions::keymap::shortcut::ModifierFlags;

    use super::*;

    fn fresh_keymap() -> BlenderKeymap {
        BlenderKeymap::loaded(&BTreeMap::new(), KeymapChoices::default()).0
    }

    fn unusual_shortcut() -> Shortcut {
        let modifiers = ModifierFlags::CONTROL.union(ModifierFlags::OPTION).union(ModifierFlags::SHIFT);

        Shortcut::pressed("j", modifiers)
    }

    #[test]
    fn an_assigned_key_binds_the_operator_in_the_guessed_keymap_and_removing_it_takes_it_away() {
        let mut keymap = fresh_keymap();
        let operator = OperatorId::VIEW3D_TOGGLE_XRAY;
        let assign = ShortcutEdit::Assign { operator, keymap: "3D View".to_owned() };

        assert!(assign.waits_for_a_key());
        assert_eq!(assign.applied_to(&mut keymap, unusual_shortcut()), Ok(()));

        let added = keymap
            .bindings_for(operator.idname())
            .into_iter()
            .find(|binding| binding.shortcut == unusual_shortcut())
            .expect("the assigned key is bound");

        assert_eq!(added.keymap, "3D View");

        let remove = ShortcutEdit::Remove { binding: added };

        assert!(!remove.waits_for_a_key());
        assert_eq!(remove.applied_to(&mut keymap, unusual_shortcut()), Ok(()));
        assert!(keymap.bindings_for(operator.idname()).iter().all(|binding| binding.shortcut != unusual_shortcut()));
    }

    #[test]
    fn a_changed_key_rebinds_the_existing_binding() {
        let mut keymap = fresh_keymap();
        let operator = OperatorId::VIEW3D_TOGGLE_XRAY;
        let bound = keymap.bindings_for(operator.idname()).into_iter().next().expect("x-ray has a default key");
        let change = ShortcutEdit::Change { binding: bound };

        assert_eq!(change.key_prompt_lines(), [CHANGE_SHORTCUT_LABEL, PRESS_A_KEY_LABEL]);
        assert_eq!(change.applied_to(&mut keymap, unusual_shortcut()), Ok(()));
        assert!(keymap.bindings_for(operator.idname()).iter().any(|binding| binding.shortcut == unusual_shortcut()));
    }

    #[test]
    fn changing_an_added_key_keeps_it_an_added_key() {
        let mut keymap = fresh_keymap();
        let idname = OperatorId::VIEW3D_TOGGLE_XRAY.idname();
        let other = Shortcut::pressed("k", unusual_shortcut().modifiers);

        assert_eq!(keymap.add(idname, "Toggle X-Ray", "Window", unusual_shortcut()), Ok(()));

        let added = keymap.added_bindings().into_iter().next().unwrap_or_else(|| panic!("the key was added"));
        let change = ShortcutEdit::Change { binding: added };

        assert_eq!(change.applied_to(&mut keymap, other.clone()), Ok(()));

        let kept: Vec<Shortcut> = keymap.added_bindings().into_iter().map(|binding| binding.shortcut).collect();

        assert_eq!(kept, [other]);
    }
}
