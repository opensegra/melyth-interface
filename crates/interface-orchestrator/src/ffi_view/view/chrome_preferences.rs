#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MiniAxesKind {
    #[default]
    Interactive,
    Simple,
    Hidden,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChromePreferences {
    pub axes: MiniAxesKind,
    pub simple_axes_points: f32,
    pub simple_axes_brightness: f32,
    pub gizmo_points: f32,
    pub shows_controls: bool,
    pub shows_playback_fps: bool,
    pub playback_fps: Option<f64>,
    pub trackball: bool,
    pub turntable_degrees_per_point: f32,
    pub trackball_sensitivity: f32,
    pub around_selection: bool,
    pub auto_depth: bool,
    pub auto_perspective: bool,
}

impl Default for ChromePreferences {
    fn default() -> Self {
        Self {
            axes: MiniAxesKind::Interactive,
            simple_axes_points: 25.0,
            simple_axes_brightness: 8.0,
            gizmo_points: 80.0,
            shows_controls: true,
            shows_playback_fps: true,
            playback_fps: None,
            trackball: false,
            turntable_degrees_per_point: 0.4,
            trackball_sensitivity: 1.0,
            around_selection: false,
            auto_depth: false,
            auto_perspective: true,
        }
    }
}
