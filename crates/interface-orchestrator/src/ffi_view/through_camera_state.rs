use glam::{Quat, Vec2, Vec3};
use melyth_action_values::document::part::id::PartId;
use melyth_actions::render_gpu_core::OrbitCamera;
use melyth_engine_session::camera_guides::CameraGuides;
use melyth_engine_session::camera_view_state::CameraViewState;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShownFrame {
    pub low: Vec2,
    pub high: Vec2,
    pub passepartout_alpha: Option<f32>,
    pub name: Option<String>,
    pub guides: CameraGuides,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThroughCamera {
    pub state: Option<CameraViewState>,
    pub remembered: CameraViewState,
    pub own_view: Option<OrbitCamera>,
    pub entering: bool,
    pub local_camera: Option<PartId>,
    pub frame: Option<ShownFrame>,
    pub locks_camera: bool,
    pub framed_pose: Option<(Vec3, Quat)>,
    pub lock_gesture: u64,
}

pub const LOCK_GESTURES_START: u64 = 1 << 62;

pub fn zoom_from_factor(factor: f32) -> f32 {
    50.0 * (2.0 * factor.sqrt() - std::f32::consts::SQRT_2)
}
