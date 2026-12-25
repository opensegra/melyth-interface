use std::collections::HashMap;

use melyth_actions::render_gpu_core::OrbitCamera;

pub fn a_view_moved_since_its_overlay_drew(drawn: &HashMap<u32, OrbitCamera>, shown: &[(u32, OrbitCamera)]) -> bool {
    shown.iter().any(|(view, camera)| drawn.get(view) != Some(camera))
}

#[cfg(test)]
mod tests {
    use super::a_view_moved_since_its_overlay_drew;
    use glam::Quat;
    use melyth_actions::render_gpu_core::camera::orbit_camera_startup::OrbitCamera;
    use std::collections::HashMap;

    fn turned(camera: OrbitCamera, radians: f32) -> OrbitCamera {
        OrbitCamera { rotation: camera.rotation * Quat::from_rotation_z(radians), ..camera }
    }

    #[test]
    fn an_overlay_that_drew_the_views_own_camera_needs_no_further_draw() {
        let camera = OrbitCamera::startup();
        let drawn = HashMap::from([(3, camera)]);

        assert!(!a_view_moved_since_its_overlay_drew(&drawn, &[(3, camera)]));
    }

    #[test]
    fn a_turned_view_an_unknown_view_and_a_zoomed_one_each_ask_for_a_draw() {
        let camera = OrbitCamera::startup();
        let drawn = HashMap::from([(3, camera)]);
        let zoomed = OrbitCamera { distance: camera.distance * 2.0, ..camera };

        assert!(a_view_moved_since_its_overlay_drew(&drawn, &[(3, turned(camera, 0.01))]));
        assert!(a_view_moved_since_its_overlay_drew(&drawn, &[(4, camera)]));
        assert!(a_view_moved_since_its_overlay_drew(&drawn, &[(3, zoomed)]));
        assert!(a_view_moved_since_its_overlay_drew(&HashMap::new(), &[(3, camera)]));
    }

    #[test]
    fn no_shown_view_asks_for_nothing() {
        assert!(!a_view_moved_since_its_overlay_drew(&HashMap::new(), &[]));
    }
}
