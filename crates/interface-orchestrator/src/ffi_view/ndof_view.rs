use glam::Vec3;
use melyth_actions::render_viewport_tools::{NdofMode, NdofSettings, projected_pixel};

use crate::ffi_view::view::view_core::View;

const RING_SIDES: usize = 13;

pub struct NdofAxisGuide {
    pub centre: Option<[f32; 2]>,
    pub ends: [Option<[f32; 2]>; 2],
    pub ring: Vec<[f32; 2]>,
}

pub struct NdofScreenGuide {
    pub axis: Option<NdofAxisGuide>,
    pub centre: Option<[f32; 2]>,
}

impl View {
    pub fn ndof_guide(&self, settings: &NdofSettings, shows_axis: bool, shows_centre: bool) -> Option<NdofScreenGuide> {
        let orbit = self.ndof_orbit.filter(|orbit| orbit.angle != 0.0)?;
        let size = self.size_pixels();
        let pixel = |point: Vec3| projected_pixel(&self.camera, point, size).map(|at| [at.x, at.y]);
        let axis_guide = (shows_axis && !self.locks_rotation()).then(|| {
            let centre = self.camera.target;
            let reach = orbit.axis.normalize_or_zero() * self.camera.distance;

            let axis = orbit.axis.normalize_or_zero();
            let turn = glam::Quat::from_rotation_arc(Vec3::Z, axis);
            let radius = 0.05 * self.camera.distance;
            let ring: Vec<[f32; 2]> = (0..RING_SIDES)
                .filter_map(|side| {
                    let angle = side as f32 * std::f32::consts::TAU / RING_SIDES as f32;

                    pixel(centre + turn * Vec3::new(angle.cos(), angle.sin(), 0.0) * radius)
                })
                .collect();

            NdofAxisGuide { centre: pixel(centre), ends: [pixel(centre - reach), pixel(centre + reach)], ring }
        });
        let centre_guide = (shows_centre
            && settings.orbits_around_centre()
            && settings.orbit_center_auto
            && !self.lock_target_is_set())
        .then_some(self.ndof_centre)
        .flatten()
        .and_then(pixel);

        Some(NdofScreenGuide { axis: axis_guide, centre: centre_guide })
    }
}

pub fn ndof_settings_from(mode: u32, flags: u32) -> NdofSettings {
    let flag = |bit: u32| flags & (1 << bit) != 0;

    NdofSettings {
        mode: match mode {
            1 => NdofMode::Fly,
            2 => NdofMode::Drone,
            _ => NdofMode::Object,
        },
        lock_horizon: flag(0),
        fly_speed_auto: flag(1),
        orbit_center_auto: flag(2),
        orbit_center_selected: flag(3),
        zoom_up_down: flag(4),
        invert_pan: [flag(5), flag(6), flag(7)],
        invert_rotate: [flag(8), flag(9), flag(10)],
        helicopter: flag(11),
        camera_pan_zoom: flag(12),
    }
}
