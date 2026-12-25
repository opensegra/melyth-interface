use glam::{Quat, Vec2, Vec3};
use melyth_actions::render_gpu_core::OrbitCamera;
use melyth_screen_values::l16_ui_tools::{ANGLE_PICK_RADIUS_POINTS, AnglePick};

pub fn glided_camera(
    surface_hit_and_normal: impl FnOnce(Vec3, Vec3) -> Option<(Vec3, Vec3)>,
    camera: &OrbitCamera,
    delta_points: Vec2,
    view_size_points: (f32, f32),
) -> Option<OrbitCamera> {
    let mut panned = *camera;

    panned.pan(delta_points, view_size_points);

    let back = panned.rotation * Vec3::Z;
    let (surface_point, surface_normal) = surface_hit_and_normal(panned.eye(), -back)?;
    let normal = surface_normal.try_normalize()?;
    let rotation = (Quat::from_rotation_arc(back, normal) * panned.rotation).normalize();

    Some(OrbitCamera { target: surface_point, rotation, axis_view: None, ..panned })
}

fn view_ray(camera: &OrbitCamera, pointer_points: Vec2, view_size_points: Vec2) -> (Vec3, Vec3) {
    let back = camera.rotation * Vec3::Z;
    let on_target_plane = camera.point_at_target_depth(pointer_points, view_size_points);

    if camera.orthographic {
        return (on_target_plane + back * camera.distance, -back);
    }

    let eye = camera.eye();

    (eye, (on_target_plane - eye).normalize_or_zero())
}

pub fn angle_pick_started(
    surface_hit_and_normal: impl FnOnce(Vec3, Vec3) -> Option<(Vec3, Vec3)>,
    camera: &OrbitCamera,
    pointer_points: Vec2,
    view_size_points: Vec2,
) -> Option<AnglePick> {
    let (origin, direction) = view_ray(camera, pointer_points, view_size_points);
    let (pivot, surface_normal) = surface_hit_and_normal(origin, direction)?;
    let normal = surface_normal.try_normalize()?;

    Some(AnglePick { start: *camera, pivot, normal, distance_metres: (camera.eye() - pivot).length().max(0.05) })
}

pub fn angle_picked_camera(pick: &AnglePick, offset_points: Vec2) -> OrbitCamera {
    let start_right = pick.start.rotation * Vec3::X;
    let right = (start_right - pick.normal * start_right.dot(pick.normal)).try_normalize().unwrap_or_else(|| pick.normal.any_orthonormal_vector());
    let up = pick.normal.cross(right);
    let across = offset_points / ANGLE_PICK_RADIUS_POINTS;
    let across = if across.length() > 1.0 { across.normalize() } else { across };
    let direction = (right * across.x - up * across.y + pick.normal * (1.0 - across.length_squared()).max(0.0).sqrt()).normalize();
    let back = pick.start.rotation * Vec3::Z;
    let rotation = (Quat::from_rotation_arc(back, direction) * pick.start.rotation).normalize();

    OrbitCamera { target: pick.pivot, rotation, distance: pick.distance_metres, axis_view: None, ..pick.start }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRONT_FACE_HEIGHT_METRES: f32 = 1.0;

    fn front_face_hit(origin: Vec3, direction: Vec3) -> Option<(Vec3, Vec3)> {
        let along = (FRONT_FACE_HEIGHT_METRES - origin.z) / direction.z;
        let hit = origin + direction * along;

        (hit.x.abs() <= 1.0 && hit.y.abs() <= 1.0).then_some((hit, Vec3::Z))
    }

    #[test]
    fn gliding_over_the_start_up_cube_keeps_the_distance_and_faces_the_surface_under_the_view() {
        let camera = OrbitCamera { target: Vec3::ZERO, rotation: Quat::IDENTITY, distance: 3.0, ..OrbitCamera::startup() };
        let glided = glided_camera(front_face_hit, &camera, Vec2::new(-20.0, 10.0), (800.0, 600.0))
            .unwrap_or_else(|| panic!("the cube's front face is under the view"));

        assert!((glided.target.z - 1.0).abs() < 1e-4, "the target sits on the front face at z = 1: {}", glided.target);
        assert!(glided.target.x > 0.0 && glided.target.y > 0.0, "it moved with the drag: {}", glided.target);
        assert!((glided.distance - 3.0).abs() < 1e-6);
        assert!((glided.eye() - glided.target - Vec3::Z * 3.0).length() < 1e-4, "the eye is 3 m out along the face normal");
    }

    #[test]
    fn gliding_off_every_surface_leaves_the_view_where_it_was() {
        let camera = OrbitCamera { target: Vec3::new(50.0, 0.0, 0.0), rotation: Quat::IDENTITY, distance: 3.0, ..OrbitCamera::startup() };

        assert!(glided_camera(front_face_hit, &camera, Vec2::new(5.0, 0.0), (800.0, 600.0)).is_none());
    }

    #[test]
    fn an_angle_pick_starts_on_the_surface_under_the_pointer_and_looks_straight_at_it_from_the_centre() {
        let camera = OrbitCamera { target: Vec3::ZERO, rotation: Quat::IDENTITY, distance: 5.0, ..OrbitCamera::startup() };
        let view_size = Vec2::new(800.0, 600.0);
        let pick = angle_pick_started(front_face_hit, &camera, view_size / 2.0, view_size)
            .unwrap_or_else(|| panic!("the cube's front face is under the centre"));

        assert!((pick.pivot - Vec3::Z).length() < 1e-4, "{}", pick.pivot);
        assert!((pick.normal - Vec3::Z).length() < 1e-4);
        assert!((pick.distance_metres - 4.0).abs() < 1e-4);

        let straight = angle_picked_camera(&pick, Vec2::ZERO);

        assert!((straight.eye() - Vec3::new(0.0, 0.0, 5.0)).length() < 1e-4, "{}", straight.eye());
    }

    #[test]
    fn dragging_to_the_rim_of_the_angle_pick_looks_along_the_surface_from_that_side() {
        let pick = AnglePick {
            start: OrbitCamera { target: Vec3::ZERO, rotation: Quat::IDENTITY, distance: 4.0, ..OrbitCamera::startup() },
            pivot: Vec3::Z,
            normal: Vec3::Z,
            distance_metres: 4.0,
        };
        let from_right = angle_picked_camera(&pick, Vec2::new(ANGLE_PICK_RADIUS_POINTS * 2.0, 0.0));
        let from_above = angle_picked_camera(&pick, Vec2::new(0.0, -ANGLE_PICK_RADIUS_POINTS * 0.5));

        assert!((from_right.eye() - (Vec3::Z + Vec3::X * 4.0)).length() < 1e-3, "{}", from_right.eye());
        assert!((from_right.target - Vec3::Z).length() < 1e-6);
        assert!(from_above.eye().y > 0.0 && from_above.eye().z > 1.0, "dragging up looks from above: {}", from_above.eye());
        assert!((from_above.distance - 4.0).abs() < 1e-6);
    }
}
