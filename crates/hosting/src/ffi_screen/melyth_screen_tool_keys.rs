use crate::part_hosts::viewport_host::viewport_chrome_of;
use melyth_actions::keymap_requests::held_keymap::HeldKeymap;
use melyth_interface::popup::tooltip_spec::TooltipSpec;
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::melyth_screen_tool_keys::{active_keymaps, member_of};
use melyth_interface::viewport_chrome::tool_slots::ToolSlot;
use melyth_screen_values::screen_layout::editor_tool::ToolMember;
use melyth_screen_values::screen_layout::toolbar_popup_keys::ToolbarPopupKeys;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

pub fn shown_viewport_mode(screen: &InterfaceScreen) -> ViewportMode {
    screen
        .every_shown_area()
        .filter_map(viewport_chrome_of)
        .find_map(|region| ViewportMode::from_engine_mode(region.snapshot().mode.identifier()))
        .unwrap_or(ViewportMode::Object)
}

pub fn shown_tool_record_mode(screen: &InterfaceScreen) -> Option<&'static str> {
    let snapshot = screen.every_shown_area().find_map(viewport_chrome_of)?.snapshot();

    snapshot.mode.tool_record_mode(snapshot.object_kind)
}

fn shown_tool_slots(screen: &InterfaceScreen) -> Vec<ToolSlot> {
    screen
        .every_shown_area()
        .find_map(viewport_chrome_of)
        .map(|region| region.snapshot().tool_groups.iter().flat_map(|group| group.slots.iter().cloned()).collect())
        .unwrap_or_default()
}

pub fn key_the_tool_tooltip(screen: &InterfaceScreen, spec: &mut TooltipSpec, title: &str) {
    let slots = shown_tool_slots(screen);
    let Some(slot) = slots.iter().find(|slot| slot.member_titled(title).is_some()) else {
        return;
    };
    let Some(member) = slot.member_titled(title).map(member_of) else {
        return;
    };

    let group: Vec<ToolMember> = slot.members.iter().map(member_of).collect();
    let members: Vec<ToolMember> = slots.iter().flat_map(|slot| slot.members.iter()).map(member_of).collect();
    let mode = shown_viewport_mode(screen);
    let recorded_mode = shown_tool_record_mode(screen);
    let active = active_keymaps(Some(AreaFamily::Viewport), mode, screen.active_tool_of(AreaFamily::Viewport));
    let (shortcut, cycle) = HeldKeymap::read(|keymap| {
        let popup_key = ToolbarPopupKeys::assign_for_mode(&members, &active, keymap, recorded_mode)
            .into_iter()
            .find(|(assigned, _)| assigned.title == member.title)
            .map(|(_, key)| key);

        ToolbarPopupKeys::tool_shortcuts_for_mode(&member, &group, popup_key.as_ref(), &active, keymap, recorded_mode)
    });

    spec.operator_shortcut = shortcut;
    spec.cycle_shortcut = cycle;
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_screen_values::workspace::pointer_keymaps::PointerKeymaps;

    #[test]
    fn the_viewport_in_object_mode_leaves_out_the_other_modes_keymaps() {
        let named = active_keymaps(Some(AreaFamily::Viewport), ViewportMode::Object, None);

        assert!(named.contains("Object Mode"), "{named:?}");
        assert!(!named.contains("Mesh"), "{named:?}");
        assert!(!named.contains("Sculpt"), "{named:?}");
    }

    #[test]
    fn the_active_tool_brings_its_own_keymap_to_the_viewport() {
        let named = active_keymaps(Some(AreaFamily::Viewport), ViewportMode::Object, Some("Move"));
        let tool = PointerKeymaps::tool_keymap("Move");

        assert!(named.contains(&tool), "{tool} is not among {named:?}");
    }

    #[test]
    fn a_window_bar_has_only_the_global_keymaps_to_press_in() {
        assert!(active_keymaps(Some(AreaFamily::TopBar), ViewportMode::Object, None).is_empty());
        assert_eq!(AreaFamily::StatusBar.editor_family(), None);
    }
}
