use std::collections::BTreeMap;

use melyth_interface_draw::point_rect::PointRect;
use melyth_screen::input::interaction_timings::InteractionPercentiles;
use serde::Serialize;

use crate::host_viewport_layers::LayerChanges;
use serde_json::Value;

pub(crate) fn rect_points(rect: PointRect) -> [f32; 4] {
    [rect.x, rect.y, rect.width, rect.height]
}

pub(crate) fn reply_value(typed: &impl Serialize) -> Value {
    serde_json::to_value(typed).unwrap_or(Value::Null)
}

#[derive(Serialize)]
pub(crate) struct ListedControl<'control> {
    pub(crate) id: &'control str,
    pub(crate) area: Option<i64>,
    pub(crate) role: &'static str,
    pub(crate) acts: &'static str,
    pub(crate) enabled: bool,
    pub(crate) tooltip: Option<&'control str>,
    pub(crate) operator: Option<&'control str>,
    pub(crate) property: Option<&'control str>,
    pub(crate) in_popup: bool,
    pub(crate) rect: [f32; 4],
}

#[derive(Serialize)]
pub(crate) struct UnroutedTrace {
    pub(crate) routed: bool,
}

#[derive(Serialize)]
pub(crate) struct RouteTrace {
    pub(crate) area: Option<i64>,
    pub(crate) control: Option<String>,
    pub(crate) control_enabled: bool,
    pub(crate) stop: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct ControlChanges {
    pub(crate) appeared: Vec<String>,
    pub(crate) disappeared: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) played: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) ignored: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) trace: Option<Value>,
}

#[derive(Serialize)]
pub(crate) struct HoveredContext {
    pub(crate) area: Option<i64>,
    pub(crate) workspace: Option<String>,
    pub(crate) popup_open: bool,
    pub(crate) popups: Vec<&'static str>,
}

#[derive(Serialize)]
pub(crate) struct AreaFrames {
    pub(crate) id: i64,
    pub(crate) family: &'static str,
    pub(crate) outer: [f32; 4],
    pub(crate) frame: [f32; 4],
    pub(crate) content: [f32; 4],
}

#[derive(Serialize)]
pub(crate) struct ControlListing {
    pub(crate) controls: Vec<Value>,
    pub(crate) this: HoveredContext,
    pub(crate) areas: Vec<AreaFrames>,
    pub(crate) shown: usize,
    pub(crate) from: usize,
    pub(crate) next: Option<usize>,
    pub(crate) duplicated: Vec<String>,
    pub(crate) unrouted: Vec<String>,
}

#[derive(Serialize)]
pub(crate) struct TypedText {
    pub(crate) typed: String,
}

#[derive(Serialize)]
pub(crate) struct SetValue {
    pub(crate) set: String,
}

#[derive(Serialize)]
pub(crate) struct RanOperator<'operator> {
    pub(crate) ran: &'operator str,
}

#[derive(Serialize)]
pub(crate) struct RanStep<'step> {
    pub(crate) ran: Option<&'step Value>,
}

#[derive(Serialize)]
pub(crate) struct OutsideControl<'control> {
    pub(crate) id: &'control str,
    pub(crate) rect: [f32; 4],
}

#[derive(Serialize)]
pub(crate) struct OverlappingControls {
    pub(crate) ids: [String; 2],
}

#[derive(Serialize)]
pub(crate) struct LayoutFaults<'control> {
    pub(crate) counted: usize,
    pub(crate) shared_ids: Vec<String>,
    pub(crate) nameless: usize,
    pub(crate) outside_the_window: Vec<OutsideControl<'control>>,
    pub(crate) overlapping: Vec<OverlappingControls>,
}

#[derive(Serialize)]
pub(crate) struct EndedPlayback {
    pub(crate) playing: bool,
}

#[derive(Serialize)]
pub(crate) struct StartedCase {
    pub(crate) started: bool,
}

#[derive(Serialize)]
pub(crate) struct ShownScreen<Closed: Serialize> {
    pub(crate) workspace: String,
    pub(crate) mode: String,
    pub(crate) popups_closed: Closed,
    pub(crate) controls: usize,
}

#[derive(Serialize)]
pub(crate) struct SavedScreenshot<Size: Serialize> {
    pub(crate) path: String,
    pub(crate) width_points: f32,
    pub(crate) height_points: f32,
    pub(crate) width_pixels: Size,
    pub(crate) height_pixels: Size,
    pub(crate) pixels_per_point: f32,
}

#[derive(Serialize)]
pub(crate) struct KeymapProbe {
    pub(crate) asked: String,
    pub(crate) key: String,
    pub(crate) hovered_area: Option<i64>,
    pub(crate) family: Option<String>,
    pub(crate) focus_passes_through: bool,
    pub(crate) popups_open: bool,
    pub(crate) mode: String,
    pub(crate) tool: Option<String>,
    pub(crate) keymaps: Vec<String>,
    pub(crate) operator: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct PaintingTally {
    pub(crate) composes: u64,
    pub(crate) reused_composes: u64,
    pub(crate) areas_shown: u64,
    pub(crate) areas_relaid: u64,
    pub(crate) items_composed: u64,
    pub(crate) needed_share: f64,
    pub(crate) painted_share: f64,
    pub(crate) overpaint: f64,
}

#[derive(Serialize)]
pub(crate) struct KindTimings {
    pub(crate) count: usize,
    pub(crate) latency: Option<InteractionPercentiles>,
    pub(crate) work: Option<InteractionPercentiles>,
    pub(crate) engine: Option<InteractionPercentiles>,
    pub(crate) interface: Option<InteractionPercentiles>,
    pub(crate) composes_per_event: u64,
    pub(crate) areas_relaid_per_event: u64,
    pub(crate) relaid_square_points_per_event: f64,
}

#[derive(Serialize)]
pub(crate) struct ViewCensus {
    pub(crate) held: usize,
    pub(crate) shown: Vec<u32>,
    pub(crate) areas: Vec<i64>,
}

#[derive(Serialize)]
pub(crate) struct InteractionReport {
    pub(crate) kinds: BTreeMap<String, KindTimings>,
    pub(crate) paint: Option<InteractionPercentiles>,
    pub(crate) painting: PaintingTally,
    pub(crate) turns: u64,
    pub(crate) viewport_renders: u64,
    pub(crate) viewport_redraws_asked: u64,
    pub(crate) viewport_redraw_tags: u64,
    pub(crate) views: ViewCensus,
    pub(crate) layers: LayerChanges,
}
