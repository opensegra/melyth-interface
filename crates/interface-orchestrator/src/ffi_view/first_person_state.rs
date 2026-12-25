use std::time::Instant;

use melyth_action_values::document::part::id::PartId;
use melyth_actions::render_gpu_core::OrbitCamera;
use melyth_actions::render_viewport_tools::Walk;
use melyth_actions::render_viewport_tools::WalkStatus;
use crate::fly_navigation::Fly;
use crate::fly_navigation::FlyStatus;

pub enum Navigator {
    Walk(Walk),
    Fly(Fly),
}

pub struct FirstPerson {
    pub navigator: Navigator,
    pub started: Instant,
    pub before: OrbitCamera,
    pub camera_object: Option<(PartId, u64)>,
    pub frame_pixels: (glam::Vec2, glam::Vec2),
}

impl FirstPerson {
    pub fn seconds(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    pub fn pose(&self) -> (glam::Vec3, glam::Quat) {
        match &self.navigator {
            Navigator::Walk(walk) => (walk.eye, walk.rotation),
            Navigator::Fly(fly) => (fly.eye, fly.rotation),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirstPersonRefusal {
    OffsetLocked = 1,
    RotationLocked = 2,
    AlreadyNavigating = 3,
}

pub enum FirstPersonViewStatus {
    Walk { frame: [f32; 4], status: WalkStatus, base_speed: f32, jump_height: f32 },
    Fly { frame: [f32; 4], status: FlyStatus, centre: [f32; 2] },
}

impl FirstPersonViewStatus {
    pub fn frame(&self) -> [f32; 4] {
        match self {
            FirstPersonViewStatus::Walk { frame, .. } | FirstPersonViewStatus::Fly { frame, .. } => *frame,
        }
    }

    pub fn flies(&self) -> bool {
        matches!(self, FirstPersonViewStatus::Fly { .. })
    }
}
