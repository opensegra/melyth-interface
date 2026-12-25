use std::collections::BTreeMap;

use melyth_interface_draw::draw_list::DrawList;
use melyth_interface::hit_path::hit_list::{HitList, WidgetKind};

pub const HEADER_HEIGHT: &str = "header height (points)";
pub const WIDGET_UNIT: &str = "widget unit (points)";
pub const BLOCK_WIDTH: &str = "popover block width (points)";
pub const CHOICE_OPTIONS: &str = "choice option controls";
pub const TOGGLE_CONTROLS: &str = "toggle controls";
pub const TIP_PADDING_ACROSS: &str = "tooltip padding across (shares of the tip line height)";
pub const TIP_HEIGHT: &str = "tooltip height for one line (shares of the tip line height)";
pub const BAR_HEIGHT: &str = "bar height (points)";
pub const PANEL_TITLE: &str = "panel title";
pub const OPENED_SURFACE: &str = "what the header control opens";

pub struct InterfaceShot {
    pub name: &'static str,
    pub draw: DrawList,
    pub width_points: f32,
    pub height_points: f32,
    pub shown_height_points: f32,
    pub note: String,
    pub measures: BTreeMap<&'static str, f32>,
    pub words: BTreeMap<&'static str, String>,
}

pub fn controls_of_kind(hits: &HitList, kind: WidgetKind) -> f32 {
    hits.targets.iter().filter(|target| target.kind == kind).count() as f32
}
