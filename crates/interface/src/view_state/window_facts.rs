use crate::top_bar::top_bar_snapshot::ButtonShown;
use crate::window_bars::status_bar_snapshot::StatusHint;
use crate::window_bars::workspace_sidebar_snapshot::SidebarWorkspace;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WindowFacts {
    pub workspaces: Vec<SidebarWorkspace>,
    pub hints: Vec<StatusHint>,
    pub modal_hints: Option<Vec<StatusHint>>,
    pub warning: Option<String>,
    pub hover_description: Option<String>,
    pub leading_inset_points: f32,
    pub area_maximized: bool,
    pub status_bar_hidden: bool,
    pub process_footprint_megabytes: Option<f64>,
    pub ai_clients: Option<u32>,
    pub check_views: ButtonShown,
    pub shows_statistics: bool,
    pub shows_duration: bool,
    pub shows_memory: bool,
    pub shows_version: bool,
    pub hides_extensions_updates: bool,
}
