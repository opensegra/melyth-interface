use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::sequencer::strip::view::SequencerViewType;
use melyth_action_values::video_editing::strip_side::StripSide;
use melyth_actions::operator_ids::Action;
use melyth_foundation::names::name_words::words_after;

use crate::media_editors::clip_header_operation::ClipHeaderOperation;
use crate::media_editors::media_area_settings::MediaAreaFlag;

pub const MENU_PREFIX: &str = "menu.";
pub const STRIP_CONTROL_PREFIX: &str = "sequencer.strip.";
pub const RETIMING_CONTROL_PREFIX: &str = "sequencer.retiming_key.";
pub const SIDEBAR_TAB_PREFIX: &str = "sidebar_tab.";
pub const TOOLBAR_TAB_PREFIX: &str = "toolbar_tab.";

pub const CLIP_GRAPH_KNOT_PREFIX: &str = "clip.graph_knot.";
pub const CLIP_CHANNEL_PREFIX: &str = "clip.channel.";

const SELECT: &str = "sequencer.select:";
const SELECT_EXTEND: &str = "sequencer.select_extend:";
const SELECT_HANDLE: &str = "sequencer.select.handle:";
const PREVIEW_HANDLES: &str = "sequencer.strip_handles_preview:";
const DESELECT_ALL: &str = "sequencer.select_all:deselect";
const DISPLAY_MODE_PREFIX: &str = "sequencer.display_mode_set:";
const PREVIEW_CHANNELS_PREFIX: &str = "sequencer.preview_channels_set:";
const SEQUENCER_OVERLAYS_PREFIX: &str = "sequencer.show_overlays_set:";
const CLIP_PIVOT_PREFIX: &str = "media.clip_pivot_set:";
const AREA_FLAG_PREFIX: &str = "media.area_flag_set:";
const EDIT_MASK_PREFIX: &str = "mask.active_mask_set:";
const SLIDE: &str = "transform.seq_slide:";
const SELECT_RETIMING_KEY: &str = "sequencer.select.retiming_key:";
const MOVE_RETIMING_KEYS: &str = "sequencer.retiming_key_move:";

#[derive(Clone, Debug, PartialEq)]
pub enum MediaEditorOperator {
    OpenMenu { menu_id: String },
    ClipHeader(ClipHeaderOperation),
    SelectStrip { strip: String, extend: bool },
    SelectHandle { strip: String, side: StripSide, with_neighbour: bool, extend: bool },
    DeselectAllStrips,
    MoveStrips { frames: i64, channels: i64 },
    PreviewHandles { frames: Option<i64> },
    SelectRetimingKey { strip: String, frame: i32, extend: bool },
    MoveRetimingKeys { frames: i64 },
    SetChannelMute { channel: u32, muted: bool },
    SetChannelLock { channel: u32, locked: bool },
    RenameChannel { channel: u32, name: String },
    SetViewType { view_type: SequencerViewType },
    SetPreviewTextCursor { location: [f32; 2] },
    ViewGhostBorder { region: [f32; 4] },
    Annotate { action: Box<Action> },
    EditCanvas { action: Box<Action> },
    ToggleSnapPlayhead,
    ToggleSnapSequencer,
    ToggleShowOverlayFrame,
    ResetOverlayFrame,
    AddMarker,
    SetDisplayMode { mode: &'static str },
    SetPreviewChannels { channels: &'static str },
    ShowSequencerOverlays { shown: bool },
    SetClipPivot { pivot: &'static str },
    SetAreaFlag { flag: MediaAreaFlag, shown: bool },
    EditMask { mask: u64 },
    NewMask,
}

impl MediaEditorOperator {
    pub fn operator_id(&self) -> String {
        match self {
            Self::OpenMenu { menu_id } => format!("{MENU_PREFIX}{menu_id}"),
            Self::ClipHeader(operation) => operation.operator_id(),
            Self::SelectStrip { strip, extend: false } => format!("{SELECT}{strip}"),
            Self::SelectStrip { strip, extend: true } => format!("{SELECT_EXTEND}{strip}"),
            Self::SelectHandle { strip, side, with_neighbour, extend } => {
                format!("{SELECT_HANDLE}{strip}:{side:?}:{with_neighbour}:{extend}")
            }
            Self::DeselectAllStrips => DESELECT_ALL.to_owned(),
            Self::MoveStrips { frames, channels } => format!("{SLIDE}{frames}:{channels}"),
            Self::PreviewHandles { frames: Some(frames) } => format!("{PREVIEW_HANDLES}{frames}"),
            Self::PreviewHandles { frames: None } => PREVIEW_HANDLES.to_owned(),
            Self::SelectRetimingKey { strip, frame, extend } => {
                format!("{SELECT_RETIMING_KEY}{strip}:{frame}:{extend}")
            }
            Self::MoveRetimingKeys { frames } => format!("{MOVE_RETIMING_KEYS}{frames}"),
            Self::SetChannelMute { channel, muted } => format!("{}:{muted}", channel_mute_control(*channel)),
            Self::SetChannelLock { channel, locked } => format!("{}:{locked}", channel_lock_control(*channel)),
            Self::RenameChannel { .. } => OperatorId::SEQUENCER_RENAME_CHANNEL.idname().to_owned(),
            Self::SetViewType { .. } => "sequencer.view_properties".to_owned(),
            Self::SetPreviewTextCursor { location } => preview_text_cursor_operator(*location),
            Self::ViewGhostBorder { region } => preview_ghost_border_operator(*region),
            Self::Annotate { .. } => OperatorId::GPENCIL_ANNOTATE.idname().to_owned(),
            Self::EditCanvas { .. } => OperatorId::TRANSFORM_TRANSFORM.idname().to_owned(),
            Self::ToggleSnapPlayhead => TOGGLE_SNAP_PLAYHEAD.to_owned(),
            Self::ToggleSnapSequencer => TOGGLE_SNAP_SEQUENCER.to_owned(),
            Self::ToggleShowOverlayFrame => TOGGLE_SHOW_OVERLAY_FRAME.to_owned(),
            Self::ResetOverlayFrame => RESET_OVERLAY_FRAME.to_owned(),
            Self::AddMarker => ADD_MARKER.to_owned(),
            Self::SetDisplayMode { mode } => format!("{DISPLAY_MODE_PREFIX}{mode}"),
            Self::SetPreviewChannels { channels } => format!("{PREVIEW_CHANNELS_PREFIX}{channels}"),
            Self::ShowSequencerOverlays { shown } => format!("{SEQUENCER_OVERLAYS_PREFIX}{shown}"),
            Self::SetClipPivot { pivot } => format!("{CLIP_PIVOT_PREFIX}{pivot}"),
            Self::SetAreaFlag { flag, shown } => format!("{AREA_FLAG_PREFIX}{}:{shown}", flag.path()),
            Self::EditMask { mask } => format!("{EDIT_MASK_PREFIX}{mask}"),
            Self::NewMask => OperatorId::MASK_NEW.idname().to_owned(),
        }
    }

    pub fn parse(operator_id: &str) -> Option<Self> {
        match operator_id {
            DESELECT_ALL => return Some(Self::DeselectAllStrips),
            TOGGLE_SNAP_PLAYHEAD => return Some(Self::ToggleSnapPlayhead),
            TOGGLE_SNAP_SEQUENCER => return Some(Self::ToggleSnapSequencer),
            TOGGLE_SHOW_OVERLAY_FRAME => return Some(Self::ToggleShowOverlayFrame),
            RESET_OVERLAY_FRAME => return Some(Self::ResetOverlayFrame),
            ADD_MARKER => return Some(Self::AddMarker),
            _ => {}
        }

        if let Some(menu_id) = words_after(operator_id, &["menu"], '.').filter(|menu_id| !menu_id.is_empty()) {
            return Some(Self::OpenMenu { menu_id: menu_id.to_owned() });
        }
        if let Some(strip) = operator_id.strip_prefix(SELECT_EXTEND).filter(|strip| !strip.is_empty()) {
            return Some(Self::SelectStrip { strip: strip.to_owned(), extend: true });
        }
        if let Some(strip) = operator_id.strip_prefix(SELECT).filter(|strip| !strip.is_empty()) {
            return Some(Self::SelectStrip { strip: strip.to_owned(), extend: false });
        }
        if let Some(moved) = operator_id.strip_prefix(SLIDE) {
            let (frames, channels) = moved.split_once(':')?;

            return Some(Self::MoveStrips { frames: frames.parse().ok()?, channels: channels.parse().ok()? });
        }

        parse_channel_flag(operator_id)
    }
}

fn parse_channel_flag(operator_id: &str) -> Option<MediaEditorOperator> {
    let (control_id, wanted) = operator_id.rsplit_once(':')?;
    let wanted = wanted.parse::<bool>().ok()?;
    let (channel, flag) = words_after(control_id, &["sequencer", "channel"], '.')?.rsplit_once('.')?;
    let channel = channel.parse::<u32>().ok()?;

    match flag {
        "mute" => Some(MediaEditorOperator::SetChannelMute { channel, muted: wanted }),
        "lock" => Some(MediaEditorOperator::SetChannelLock { channel, locked: wanted }),
        _ => None,
    }
}

pub const STRIP_LOCKED_ICON: &str = "LOCKED";
pub const CHANNEL_MUTED_ICON: &str = "CHECKBOX_DEHLT";
pub const CHANNEL_UNMUTED_ICON: &str = "CHECKBOX_HLT";
pub const CHANNEL_LOCKED_ICON: &str = "LOCKED";
pub const CHANNEL_UNLOCKED_ICON: &str = "UNLOCKED";

pub const CHANNEL_CONTROL_PREFIX: &str = "sequencer.channel.";

pub fn channel_mute_control(channel: u32) -> String {
    format!("{CHANNEL_CONTROL_PREFIX}{channel}.mute")
}

pub fn channel_lock_control(channel: u32) -> String {
    format!("{CHANNEL_CONTROL_PREFIX}{channel}.lock")
}

pub const PREVIEW_TEXT_CURSOR_PREFIX: &str = "sequencer.text_cursor_set:";
pub const PREVIEW_GHOST_BORDER_PREFIX: &str = "sequencer.view_ghost_border:";

pub fn preview_text_cursor_operator(location: [f32; 2]) -> String {
    format!("{PREVIEW_TEXT_CURSOR_PREFIX}{}:{}", location[0], location[1])
}

pub fn preview_ghost_border_operator(region: [f32; 4]) -> String {
    let [left, bottom, right, top] = region;

    format!("{PREVIEW_GHOST_BORDER_PREFIX}{left}:{bottom}:{right}:{top}")
}

pub const TIME_JUMP_BACKWARD: &str = "screen.time_jump:backward";
pub const TIME_JUMP_FORWARD: &str = "screen.time_jump:forward";
pub const TOGGLE_SNAP_PLAYHEAD: &str = "tool_settings.use_snap_playhead";
pub const TOGGLE_SNAP_SEQUENCER: &str = "property.use_snap_sequencer";
pub const TOGGLE_SHOW_OVERLAY_FRAME: &str = "property.show_overlay_frame";
pub const RESET_OVERLAY_FRAME: &str = "wm.context_set_int.scene.sequence_editor.overlay_frame";
pub const ADD_MARKER: &str = "marker.add";
