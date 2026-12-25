use std::collections::HashSet;

use melyth_actions::keymap::pressed_binding::{PressedBinding, pressed_binding, pressed_bindings};
use melyth_actions::keymap::shortcut::ModifierFlags;
use melyth_actions::keymap::shortcut::Shortcut;
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::melyth_screen_tool_keys::active_keymaps;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

pub fn bound_key_of(key: &str) -> String {
    Shortcut::pressed_key_named(key).unwrap_or_else(|| key.to_owned())
}

pub fn pressed_operator(
    key: &str,
    modifiers: ModifierFlags,
    family: Option<AreaFamily>,
    mode: ViewportMode,
    tool: Option<&str>,
) -> Option<PressedBinding> {
    pressed_binding(&bound_key_of(key), modifiers, &active_keymaps(family, mode, tool))
}

pub fn pressed_operators(key: &str, modifiers: ModifierFlags, live: &HashSet<String>) -> Vec<PressedBinding> {
    pressed_bindings(&bound_key_of(key), modifiers, live)
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::operator_connection::OperatorId;
    use melyth_actions::keymap::shortcut::Shortcut;

    #[test]
    fn a_press_over_the_viewport_names_the_operator_the_keymap_binds() {
        let pressed =
            pressed_operator("a", ModifierFlags::NONE, Some(AreaFamily::Viewport), ViewportMode::Object, None);

        assert!(pressed.is_some(), "a over the viewport in object mode runs nothing");
    }

    #[test]
    fn the_word_the_window_delivers_names_the_same_key_as_the_table_s_character() {
        let viewport = Some(AreaFamily::Viewport);
        let tabbed = pressed_operator("tab", ModifierFlags::NONE, viewport, ViewportMode::Object, None);

        assert_eq!(
            tabbed.map(|found| found.operation),
            Some("object.mode_set.edit.toggle".to_owned()),
            "a real Tab arrives as the word and found no binding"
        );
    }

    #[test]
    fn a_named_key_the_window_delivers_finds_its_global_binding() {
        let viewport = Some(AreaFamily::Viewport);
        let named = |name: &str| Shortcut::pressed_key_named(name).unwrap_or_default();
        let tabbed = pressed_operator(&named("tab"), ModifierFlags::NONE, viewport, ViewportMode::Object, None);
        let jumped = pressed_operator(
            &named("right"),
            ModifierFlags::NONE.union(ModifierFlags::SHIFT),
            viewport,
            ViewportMode::Object,
            None,
        );
        let played = pressed_operator(&named("space"), ModifierFlags::NONE, viewport, ViewportMode::Object, None);

        assert_eq!(tabbed.map(|found| found.operation), Some("object.mode_set.edit.toggle".to_owned()));
        assert_eq!(jumped.map(|found| found.operation), Some("screen.frame_jump.end".to_owned()));
        assert_eq!(played.map(|found| found.operation), Some(OperatorId::SCREEN_ANIMATION_PLAY.idname().to_owned()));
    }

    #[test]
    fn a_press_the_keymap_does_not_bind_names_no_operator() {
        assert_eq!(
            pressed_operator(
                "\u{1}",
                ModifierFlags::NONE.union(ModifierFlags::CONTROL).union(ModifierFlags::OPTION),
                Some(AreaFamily::Viewport),
                ViewportMode::Object,
                None,
            ),
            None
        );
    }
}
