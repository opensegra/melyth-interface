#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OrbitPivot {
    pub around_selection: bool,
    pub auto_depth: bool,
}

pub const ZOOM_REGION_SAMPLES: u32 = 8;

pub const VIEW_SENSOR_WIDTH_MM: f32 = 36.0;

pub const CAMERA_ZOOM_STEP: f32 = 1.2;
