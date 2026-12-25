use crate::window_bars::status_bar_snapshot::RunningJob;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonShown {
    #[default]
    Hidden,
    Disabled,
    Enabled,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TopBarWorkspace {
    pub id: String,
    pub title: String,
    pub tooltip: String,
    pub arrives: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TopBarSnapshot {
    pub workspaces: Vec<TopBarWorkspace>,
    pub shown_workspace: String,
    pub scenes: Vec<String>,
    pub active_scene: String,
    pub scene_pinned: bool,
    pub view_layers: Vec<String>,
    pub active_view_layer: String,
    pub area_maximized: bool,
    pub report_banner: Option<String>,
    pub running_job: Option<RunningJob>,
    pub process_footprint_megabytes: Option<f64>,
    pub ai_clients: Option<u32>,
    pub check_views: ButtonShown,
    pub leading_inset_points: f32,
}
