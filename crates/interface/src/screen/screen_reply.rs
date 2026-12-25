use crate::hit_path::region_event::{CursorShape, RegionCommand};
use crate::popup::popup_spec::PopupSpec;

use crate::screen::area_family::AreaFamily;
use crate::screen::window_frames::WindowEdge;

#[derive(Clone, Debug, PartialEq)]
pub struct AreaCommand {
    pub area: i64,
    pub family: AreaFamily,
    pub command: RegionCommand,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DividerMove {
    pub split_id: i64,
    pub fraction: f32,
    pub finished: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenHitOwner {
    Screen,
    Viewport { area: i64 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct TooltipPopupRequest {
    pub area: i64,
    pub control_id: String,
    pub spec: PopupSpec,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScreenReply {
    pub redraw: bool,
    pub cursor: CursorShape,
    pub tooltip: Option<String>,
    pub tooltip_popup: Option<TooltipPopupRequest>,
    pub closes_tooltip: bool,
    pub commands: Vec<AreaCommand>,
    pub divider: Option<DividerMove>,
    pub corner_pressed: Option<i64>,
    pub window_edge: Option<WindowEdgeMove>,
    pub areas_moved: bool,
    pub passes_through: bool,
    pub pointer_area: Option<i64>,
    pub hides_cursor: bool,
    pub route: Option<ScreenRoute>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteStop {
    NoAreaAtPoint,
    NoFocusedArea,
    WindowEdge,
    SplitLine,
    AreaCorner,
    BlockedByDialog { dialog_area: i64 },
    NothingPressed,
    PickingArea,
}

impl RouteStop {
    pub fn reason(self) -> String {
        match self {
            Self::NoAreaAtPoint => "no area receives this point".to_owned(),
            Self::NoFocusedArea => "no area has keyboard focus, so the key reached no area".to_owned(),
            Self::WindowEdge => "the point is on a window edge, which resizes".to_owned(),
            Self::SplitLine => "the point is on a split line between areas, which moves it".to_owned(),
            Self::AreaCorner => "the point is on an area's corner, which splits or joins it".to_owned(),
            Self::BlockedByDialog { dialog_area } => {
                format!("an open dialog in area {dialog_area} blocks the rest of the window")
            }
            Self::NothingPressed => "the release came with no press before it".to_owned(),
            Self::PickingArea => "an area is being picked to join or swap with, so the press picks it".to_owned(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScreenRoute {
    pub area: Option<i64>,
    pub family: Option<AreaFamily>,
    pub control: Option<String>,
    pub control_enabled: bool,
    pub stop: Option<RouteStop>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowEdgeMove {
    pub edge: WindowEdge,
    pub sidebar_width_points: f32,
    pub inspector_width_points: f32,
    pub outliner_share: f32,
    pub finished: bool,
}
