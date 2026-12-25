use std::time::Instant;

use crate::window_bars::byte_unit_format::format_byte_unit;
use crate::window_bars::window_bar_icons::{
    OFFLINE_ICON, ONLINE_ICON, WARNING_ICON, is_blender_icon_name, modifier_icon_of, mouse_icon_of,
};
use melyth_action_values::document::running_work_ids::JobKind;
use melyth_action_values::operator_connection::OperatorId;

pub const INFO_SEPARATOR: &str = " | ";

pub const SHOW_FOR_UPDATE_OPERATOR: &str = OperatorId::EXTENSIONS_USERPREF_SHOW_FOR_UPDATE.idname();

pub const SHOW_ONLINE_OPERATOR: &str = OperatorId::EXTENSIONS_USERPREF_SHOW_ONLINE.idname();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtensionsUpdates {
    Available { count: u32 },
    Blocked { count: u32 },
    Offline,
}

impl ExtensionsUpdates {
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Available { .. } => ONLINE_ICON,
            Self::Blocked { .. } => WARNING_ICON,
            Self::Offline => OFFLINE_ICON,
        }
    }

    pub fn count_text(&self) -> Option<String> {
        match self {
            Self::Available { count } | Self::Blocked { count } => Some(count.to_string()),
            Self::Offline => None,
        }
    }

    pub fn operator_id(&self) -> &'static str {
        self.operator().idname()
    }

    pub fn operator(&self) -> OperatorId {
        match self {
            Self::Blocked { .. } | Self::Available { .. } => OperatorId::EXTENSIONS_USERPREF_SHOW_FOR_UPDATE,
            Self::Offline => OperatorId::EXTENSIONS_USERPREF_SHOW_ONLINE,
        }
    }

    pub fn tooltip(&self) -> &'static str {
        match self {
            Self::Available { .. } => "Show the extensions an update is offered for",
            Self::Blocked { .. } => "Show the extensions that are blocked",
            Self::Offline => "Online access is off: show the network settings",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HintInput {
    Icon(String),
    Key(String),
}

impl HintInput {
    pub fn from_token(token: &str) -> Self {
        if is_blender_icon_name(token) {
            return HintInput::Icon(token.to_owned());
        }

        match mouse_icon_of(token).or_else(|| modifier_icon_of(token)) {
            Some(icon) => HintInput::Icon(icon.to_owned()),
            None => HintInput::Key(token.to_owned()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusHint {
    pub inputs: Vec<HintInput>,
    pub label: String,
}

impl StatusHint {
    pub fn from_pair(inputs: &str, label: &str) -> Self {
        Self { inputs: inputs.split_whitespace().map(HintInput::from_token).collect(), label: label.to_owned() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunningJob {
    pub id: u64,
    pub title: String,
    pub done: u64,
    pub total: u64,
    pub others_running: usize,
    pub kind: JobKind,
    pub stopping: bool,
    pub shows_render_view: bool,
    pub started: Instant,
}

impl RunningJob {
    pub fn fraction_done(&self) -> f32 {
        if self.total == 0 {
            return 0.0;
        }

        (self.done as f64 / self.total as f64).clamp(0.0, 1.0) as f32
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatusBarSnapshot {
    pub hints: Vec<StatusHint>,
    pub hover_description: Option<String>,
    pub warning: Option<String>,
    pub job: Option<RunningJob>,
    pub statistics: Option<String>,
    pub scene_duration: Option<String>,
    pub allocator_in_use_bytes: Option<u64>,
    pub version: Option<String>,
    pub extensions_updates: Option<ExtensionsUpdates>,
}

impl StatusBarSnapshot {
    pub fn info_text(&self) -> String {
        let joined = [self.info_text_before_updates(), self.version.clone().unwrap_or_default()];

        joined.into_iter().filter(|field| !field.is_empty()).collect::<Vec<_>>().join(INFO_SEPARATOR)
    }

    pub fn info_text_before_updates(&self) -> String {
        let memory = self.allocator_in_use_bytes.map(|bytes| format!("Memory: {}", format_byte_unit(bytes)));
        let fields = [self.statistics.as_deref(), self.scene_duration.as_deref(), memory.as_deref()];

        fields.into_iter().flatten().filter(|field| !field.is_empty()).collect::<Vec<_>>().join(INFO_SEPARATOR)
    }
}
