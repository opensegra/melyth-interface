use crate::ffi_editor_snapshots::melyth_timeline_snapshot::apply_timeline_operation;
use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::melyth_screen_operator::ran_operator_in_area;
use crate::operator_connector::{readiness, readiness_of_field};
use melyth_action_values::operator_connection::operator_call::OperatorCall;
use melyth_action_values::operator_connection::operator_place::OperatorPlace;
use melyth_action_values::operator_connection::operator_readiness::Readiness;
use melyth_actions::keymap::bound_operation::BoundOperation;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::screen::melyth_screen_keymap_runs::cycled_editor_shown;
use melyth_interface::screen::melyth_screen_keymap_runs::cycled_tool_title;
use melyth_interface::screen::melyth_screen_keymap_runs::{
    KeymapRun, ScreenKeymapPress, pressed_binding_of, tool_setting_toggle,
};
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::view_state::screen_entry::ScreenEntry;
use melyth_interface::viewport_chrome::chrome_command::ChromeCommand;
use melyth_interface_orchestrator::size_edit::size_edit_polls;

pub fn binding_polls(melyth: &mut MelythEngine, bound: &BoundOperation) -> bool {
    if let BoundOperation::Operator { operator, .. } = bound
        && !size_edit_polls(&*melyth.engine.published_snapshot(), *operator)
    {
        return false;
    }

    let place = OperatorPlace::default();
    let found = match bound {
        BoundOperation::Operator { operator, choice } => {
            readiness(melyth, *operator, &OperatorCall { choice, place, values: &[] })
        }
        BoundOperation::Property { field } => readiness_of_field(melyth, *field, place),
        BoundOperation::Menu { .. } => None,
    };

    found.is_none_or(Readiness::polls)
}

pub fn toggled_tool_setting(melyth: &mut MelythEngine, bound: &BoundOperation) -> bool {
    let Some(action) = tool_setting_toggle(&*melyth.engine.published_snapshot(), bound) else { return false };

    melyth.engine.apply_action(action).is_ok()
}

pub fn ran_pressed_binding(
    melyth: &mut MelythEngine,
    entry: &mut ScreenEntry,
    bound: &BoundOperation,
) -> Option<KeymapRun> {
    if toggled_tool_setting(melyth, bound) {
        melyth.note_unpublished_change();
        entry.screen.forget_painting();

        return Some(KeymapRun::Ran);
    }

    match pressed_binding_of(bound)? {
        ScreenKeymapPress::ShowNextWorkspace { backwards } => Some(KeymapRun::ShowNextWorkspace { backwards }),
        ScreenKeymapPress::ToggleEditMode => Some(KeymapRun::ToggleEditMode),
        ScreenKeymapPress::Timeline(operation) => {
            let applied = apply_timeline_operation(melyth, operation);

            if applied {
                melyth.note_unpublished_change();
                entry.screen.forget_painting();
            }

            applied.then_some(KeymapRun::Ran)
        }
        ScreenKeymapPress::Region(region) => {
            let area_id = operator_area_of_screen(&entry.screen)?;

            entry.screen.toggle_area_region(area_id, region).then_some(KeymapRun::Ran)
        }
        ScreenKeymapPress::Chrome(command) => {
            let area_id = operator_area_of_screen(&entry.screen)?;
            let operation = PressedOperation::Chrome(command);

            ran_operator_in_area(melyth, entry, area_id, &operation).map(|_| KeymapRun::Ran)
        }
        ScreenKeymapPress::CycleSpace(kinds) => {
            let area_id = operator_area_of_screen(&entry.screen)?;

            cycled_editor_shown(entry, area_id, &kinds).then_some(KeymapRun::Ran)
        }
        ScreenKeymapPress::CycleTool(group) => {
            let area_id = operator_area_of_screen(&entry.screen)?;
            let family = entry.screen.shown_areas().by_id(area_id)?.region().family();

            let has_group = group.contains(&entry.screen.tool_context().default_tool_title());

            if !family.uses_mode_tools() || !has_group {
                return None;
            }

            let title = cycled_tool_title(group, entry.screen.active_tool())?.to_owned();
            let operation = PressedOperation::Chrome(ChromeCommand::ActivateTool { title });

            ran_operator_in_area(melyth, entry, area_id, &operation).map(|_| KeymapRun::Ran)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::operator_connection::OperatorId;
    use melyth_interface::layout::region_frame::RegionType;
    use melyth_interface::screen::area_family::AreaFamily;
    use melyth_interface::screen::melyth_screen_keymap_runs::binding_polls_over;
    use melyth_interface::screen::melyth_screen_keymap_runs::chrome_operator_of_binding;
    use melyth_interface::screen::melyth_screen_keymap_runs::cycled_space_of_binding;
    use melyth_interface::screen::melyth_screen_keymap_runs::timeline_operator_of_binding;
    use melyth_interface::timeline::timeline_operators::TimelineOperation;
    use melyth_interface::viewport_chrome::setting_path::PROPORTIONAL_ELEMENTS_SETTING_PATH;
    use melyth_interface::viewport_chrome::setting_path::PROPORTIONAL_OBJECTS_SETTING_PATH;
    use melyth_interface::viewport_chrome::setting_path::SNAP_SETTING_PATH;
    use melyth_screen_values::screen_layout::object_mode_tools::ObjectModeTools;

    fn bound(text: &str) -> BoundOperation {
        BoundOperation::parse_bound_operation(text).expect("a keymap operation")
    }
    use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;

    #[test]
    fn a_frames_binding_names_the_timeline_operator_it_runs() {
        assert_eq!(
            timeline_operator_of_binding(&bound(OperatorId::SCREEN_ANIMATION_PLAY.idname())),
            Some(TimelineOperation::Play)
        );
        assert_eq!(
            timeline_operator_of_binding(&bound("screen.keyframe_jump.no_next")),
            Some(TimelineOperation::JumpToPreviousKey)
        );
        assert_eq!(timeline_operator_of_binding(&bound(OperatorId::OBJECT_DELETE.idname())), None);
    }

    #[test]
    fn a_context_toggle_binding_names_the_chrome_operator_it_runs() {
        assert_eq!(chrome_operator_of_binding(&bound("property.show_overlays")), Some(ChromeCommand::ToggleOverlays));
        assert_eq!(
            chrome_operator_of_binding(&bound(OperatorId::VIEW3D_TOGGLE_XRAY.idname())),
            Some(ChromeCommand::ToggleXray)
        );
        assert_eq!(chrome_operator_of_binding(&bound("property.show_region_ui")), None);
    }

    #[test]
    fn the_bound_snap_and_proportional_toggles_flip_their_own_setting() {
        let flip = |path: &str| Some(ChromeCommand::FlipSetting { path: path.to_owned() });

        assert_eq!(chrome_operator_of_binding(&bound("property.use_snap")), flip(SNAP_SETTING_PATH));
        assert_eq!(
            chrome_operator_of_binding(&bound("property.use_proportional_edit")),
            flip(PROPORTIONAL_ELEMENTS_SETTING_PATH)
        );
        assert_eq!(
            chrome_operator_of_binding(&bound("property.use_proportional_edit_objects")),
            flip(PROPORTIONAL_OBJECTS_SETTING_PATH)
        );
    }

    #[test]
    fn each_region_binding_toggles_the_region_its_flag_names() {
        assert_eq!(
            pressed_binding_of(&bound("property.show_region_toolbar")),
            Some(ScreenKeymapPress::Region(RegionType::Tools))
        );
        assert_eq!(
            pressed_binding_of(&bound("property.show_region_tool_header")),
            Some(ScreenKeymapPress::Region(RegionType::ToolHeader))
        );
        assert_eq!(
            pressed_binding_of(&bound("property.show_region_ui")),
            Some(ScreenKeymapPress::Region(RegionType::Ui))
        );
    }

    #[test]
    fn a_space_cycle_binding_names_the_editors_it_cycles_through() {
        let counted = |operation: &str| cycled_space_of_binding(&bound(operation)).map(|kinds| kinds.len());

        assert_eq!(counted("screen.space_type_set_or_cycle.node_editor"), Some(4));
        assert_eq!(counted("screen.space_type_set_or_cycle.view_3d"), Some(1));
        assert_eq!(cycled_space_of_binding(&bound("screen.space_type_set_or_cycle.nothing")), None);
    }

    #[test]
    fn w_cycles_the_3d_view_s_select_tools_from_the_group_s_first() {
        let group = &ObjectModeTools::SELECT_TOOL_TITLES;

        assert_eq!(
            pressed_binding_of(&bound("wm.tool_set_by_id.cycle.builtin.select_box")),
            Some(ScreenKeymapPress::CycleTool(group))
        );
        assert_eq!(
            cycled_tool_title(group, Some("Move")),
            Some("Tweak"),
            "a tool outside the group activates the group's current item, its first until one is chosen (space_toolsystem_common.py:1105-1138)"
        );
        assert_eq!(cycled_tool_title(group, Some("Tweak")), Some("Select Box"));
        assert_eq!(cycled_tool_title(group, Some("Select Box")), Some("Select Circle"));
        assert_eq!(cycled_tool_title(group, Some("Select Lasso")), Some("Tweak"));
    }

    #[test]
    fn a_view2d_binding_does_not_poll_over_the_3d_view() {
        assert!(!binding_polls_over(&bound(OperatorId::VIEW2D_RESET.idname()), Some(AreaFamily::Viewport)));
        assert!(binding_polls_over(
            &bound(OperatorId::VIEW2D_RESET.idname()),
            Some(AreaFamily::Animation(AnimationEditorKind::DopeSheet))
        ));
        assert!(binding_polls_over(&bound(OperatorId::VIEW3D_VIEW_ALL.idname()), Some(AreaFamily::Viewport)));
    }
}
