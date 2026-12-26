use melyth_action_values::operator_connection::OperatorId;
use std::collections::HashMap;
use std::sync::LazyLock;

pub const EDITOR_TYPE_MENU: &str = "menu.editor_type";
pub const VIEW_MENU: &str = "menu.TIME_MT_view";
pub const MARKER_MENU: &str = "menu.DOPESHEET_MT_marker";
pub const PLAYBACK_POPOVER: &str = "popup.TIME_PT_playback";
pub const KEYFRAMING_SETTINGS_POPOVER: &str = "popup.TIME_PT_keyframing_settings";
pub const AUTO_KEYING_POPOVER: &str = "popup.TIME_PT_auto_keyframing";
pub const TIME_JUMP_POPOVER: &str = "popup.TIME_PT_jump";
pub const PLAYHEAD_SNAPPING_POPOVER: &str = "popup.TIME_PT_playhead_snapping";
pub const PLAYBACK_PANEL: &str = "TIME_PT_playback";
pub const KEYFRAMING_SETTINGS_PANEL: &str = "TIME_PT_keyframing_settings";
pub const AUTO_KEYING_PANEL: &str = "TIME_PT_auto_keyframing";
pub const TIME_JUMP_PANEL: &str = "TIME_PT_jump";
pub const PLAYHEAD_SNAPPING_PANEL: &str = "TIME_PT_playhead_snapping";
pub const TOGGLE_OVERLAYS: &str = "timeline.show_overlays";
pub const OVERLAYS_POPOVER: &str = "timeline.overlays";

pub const JUMP_TO_START: &str = "screen.frame_jump:start";
pub const JUMP_TO_END: &str = "screen.frame_jump:end";
pub const JUMP_TO_PREVIOUS_KEY: &str = "screen.keyframe_jump:previous";
pub const JUMP_TO_NEXT_KEY: &str = "screen.keyframe_jump:next";
pub const PLAY: &str = OperatorId::SCREEN_ANIMATION_PLAY.idname();
pub const PLAY_REVERSE: &str = "screen.animation_play.reverse";
pub const TIME_JUMP_BACKWARD: &str = "screen.time_jump:backward";
pub const TIME_JUMP_FORWARD: &str = "screen.time_jump:forward";
pub const TOGGLE_AUTO_KEYING: &str = "tool_settings.use_keyframe_insert_auto";
pub const TOGGLE_SNAP_PLAYHEAD: &str = "tool_settings.use_snap_playhead";
pub const TOGGLE_KEYS_FROM_SELECTED_ONLY: &str = "property.show_keys_from_selected_only";
pub const KEYS_FROM_SELECTED_ONLY_PATH: &str = "scene.show_keys_from_selected_only";

pub const FRAME_CURRENT_PATH: &str = "scene.frame_current";
pub const USE_PREVIEW_RANGE_PATH: &str = "scene.use_preview_range";

pub const OVERLAYS_ARRIVES: &str = "#159";

pub const TIMELINE_EDITOR_ICON: &str = "TIME";
pub const AUTO_KEYING_OFF_ICON: &str = "RECORD_OFF";
pub const AUTO_KEYING_ON_ICON: &str = "RECORD_ON";
pub const JUMP_TO_START_ICON: &str = "REW";
pub const JUMP_TO_END_ICON: &str = "FF";
pub const PREVIOUS_KEY_ICON: &str = "PREV_KEYFRAME";
pub const NEXT_KEY_ICON: &str = "NEXT_KEYFRAME";
pub const PLAY_ICON: &str = "PLAY";
pub const PLAY_REVERSE_ICON: &str = "PLAY_REVERSE";
pub const PAUSE_ICON: &str = "PAUSE";
pub const TIME_BACKWARD_ICON: &str = "FRAME_PREV";
pub const TIME_FORWARD_ICON: &str = "FRAME_NEXT";
pub const SNAP_PLAYHEAD_OFF_ICON: &str = "PLAYHEAD_SNAP_OFF";
pub const SNAP_PLAYHEAD_ON_ICON: &str = "PLAYHEAD_SNAP_ON";
pub const PREVIEW_RANGE_ICON: &str = "PREVIEW_RANGE";
pub const OVERLAYS_ICON: &str = "OVERLAY";
pub const KEY_ICON: &str = "KEYFRAME";
pub const SELECTED_KEY_ICON: &str = "KEYFRAME_HLT";
pub const NUMBER_LEFT_ARROW_ICON: &str = "LEFTARROW_THIN";
pub const NUMBER_RIGHT_ARROW_ICON: &str = "RIGHTARROW_THIN";

pub const TIMELINE_ICONS: [&str; 20] = [
    TIMELINE_EDITOR_ICON,
    AUTO_KEYING_OFF_ICON,
    AUTO_KEYING_ON_ICON,
    JUMP_TO_START_ICON,
    JUMP_TO_END_ICON,
    PREVIOUS_KEY_ICON,
    NEXT_KEY_ICON,
    PLAY_ICON,
    PLAY_REVERSE_ICON,
    PAUSE_ICON,
    TIME_BACKWARD_ICON,
    TIME_FORWARD_ICON,
    SNAP_PLAYHEAD_OFF_ICON,
    SNAP_PLAYHEAD_ON_ICON,
    PREVIEW_RANGE_ICON,
    OVERLAYS_ICON,
    KEY_ICON,
    SELECTED_KEY_ICON,
    NUMBER_LEFT_ARROW_ICON,
    NUMBER_RIGHT_ARROW_ICON,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimelinePopup {
    Playback,
    KeyframingSettings,
    AutoKeying,
    TimeJump,
    PlayheadSnapping,
}

impl TimelinePopup {
    pub fn control_id(self) -> &'static str {
        match self {
            TimelinePopup::Playback => PLAYBACK_POPOVER,
            TimelinePopup::KeyframingSettings => KEYFRAMING_SETTINGS_POPOVER,
            TimelinePopup::AutoKeying => AUTO_KEYING_POPOVER,
            TimelinePopup::TimeJump => TIME_JUMP_POPOVER,
            TimelinePopup::PlayheadSnapping => PLAYHEAD_SNAPPING_POPOVER,
        }
    }

    pub fn panel_id(self) -> &'static str {
        match self {
            TimelinePopup::Playback => PLAYBACK_PANEL,
            TimelinePopup::KeyframingSettings => KEYFRAMING_SETTINGS_PANEL,
            TimelinePopup::AutoKeying => AUTO_KEYING_PANEL,
            TimelinePopup::TimeJump => TIME_JUMP_PANEL,
            TimelinePopup::PlayheadSnapping => PLAYHEAD_SNAPPING_PANEL,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimelineOperation {
    JumpToStart,
    JumpToEnd,
    JumpToPreviousKey,
    JumpToNextKey,
    Play,
    PlayReverse,
    TimeJumpBackward,
    TimeJumpForward,
    ToggleAutoKeying,
    ToggleSnapPlayhead,
    ToggleKeysFromSelectedOnly,
    ToggleOverlays,
    Overlays,
    Popup(TimelinePopup),
}

static TIMELINE_OPERATIONS_BY_ID: LazyLock<HashMap<&'static str, TimelineOperation>> = LazyLock::new(|| {
    TimelineOperation::ALL.into_iter().map(|operation| (operation.operator_id(), operation)).collect()
});

impl TimelineOperation {
    pub const ALL: [TimelineOperation; 18] = [
        TimelineOperation::JumpToStart,
        TimelineOperation::JumpToEnd,
        TimelineOperation::JumpToPreviousKey,
        TimelineOperation::JumpToNextKey,
        TimelineOperation::Play,
        TimelineOperation::PlayReverse,
        TimelineOperation::TimeJumpBackward,
        TimelineOperation::TimeJumpForward,
        TimelineOperation::ToggleAutoKeying,
        TimelineOperation::ToggleSnapPlayhead,
        TimelineOperation::ToggleKeysFromSelectedOnly,
        TimelineOperation::ToggleOverlays,
        TimelineOperation::Overlays,
        TimelineOperation::Popup(TimelinePopup::Playback),
        TimelineOperation::Popup(TimelinePopup::KeyframingSettings),
        TimelineOperation::Popup(TimelinePopup::AutoKeying),
        TimelineOperation::Popup(TimelinePopup::TimeJump),
        TimelineOperation::Popup(TimelinePopup::PlayheadSnapping),
    ];

    pub fn parse(operator_id: &str) -> Option<TimelineOperation> {
        TIMELINE_OPERATIONS_BY_ID.get(operator_id).copied()
    }

    pub fn operator_id(self) -> &'static str {
        match self {
            TimelineOperation::JumpToStart => JUMP_TO_START,
            TimelineOperation::JumpToEnd => JUMP_TO_END,
            TimelineOperation::JumpToPreviousKey => JUMP_TO_PREVIOUS_KEY,
            TimelineOperation::JumpToNextKey => JUMP_TO_NEXT_KEY,
            TimelineOperation::Play => PLAY,
            TimelineOperation::PlayReverse => PLAY_REVERSE,
            TimelineOperation::TimeJumpBackward => TIME_JUMP_BACKWARD,
            TimelineOperation::TimeJumpForward => TIME_JUMP_FORWARD,
            TimelineOperation::ToggleAutoKeying => TOGGLE_AUTO_KEYING,
            TimelineOperation::ToggleSnapPlayhead => TOGGLE_SNAP_PLAYHEAD,
            TimelineOperation::ToggleKeysFromSelectedOnly => TOGGLE_KEYS_FROM_SELECTED_ONLY,
            TimelineOperation::ToggleOverlays => TOGGLE_OVERLAYS,
            TimelineOperation::Overlays => OVERLAYS_POPOVER,
            TimelineOperation::Popup(popup) => popup.control_id(),
        }
    }
}
