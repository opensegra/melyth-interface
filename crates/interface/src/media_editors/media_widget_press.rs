use crate::media_editors::media_editor_operators::{
    CLIP_CHANNEL_PREFIX, CLIP_GRAPH_KNOT_PREFIX, RETIMING_CONTROL_PREFIX, SIDEBAR_TAB_PREFIX, STRIP_CONTROL_PREFIX,
    TOOLBAR_TAB_PREFIX, channel_lock_control, channel_mute_control,
};

#[derive(Clone, Debug, PartialEq)]
pub enum MediaWidgetPress {
    SidebarTab { tab: String },
    ToolbarTab { tab: String },
    ChannelMute { channel: u32 },
    ChannelLock { channel: u32 },
    Strip { strip: String },
    RetimingKey { strip: String, frame: i32 },
    Tool { title: String },
    ClipChannel { index: usize },
    GraphKnot { frame: f32, height: f32 },
}

impl MediaWidgetPress {
    pub fn control_id(&self) -> String {
        match self {
            MediaWidgetPress::SidebarTab { tab } => format!("{SIDEBAR_TAB_PREFIX}{tab}"),
            MediaWidgetPress::ToolbarTab { tab } => format!("{TOOLBAR_TAB_PREFIX}{tab}"),
            MediaWidgetPress::ChannelMute { channel } => channel_mute_control(*channel),
            MediaWidgetPress::ChannelLock { channel } => channel_lock_control(*channel),
            MediaWidgetPress::Strip { strip } => format!("{STRIP_CONTROL_PREFIX}{strip}"),
            MediaWidgetPress::RetimingKey { strip, frame } => format!("{RETIMING_CONTROL_PREFIX}{strip}:{frame}"),
            MediaWidgetPress::Tool { title } => format!("tool.{title}"),
            MediaWidgetPress::ClipChannel { index } => format!("{CLIP_CHANNEL_PREFIX}{index}"),
            MediaWidgetPress::GraphKnot { frame, height } => format!("{CLIP_GRAPH_KNOT_PREFIX}{frame}:{height}"),
        }
    }
}
