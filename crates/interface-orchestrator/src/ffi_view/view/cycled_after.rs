use glam::Vec2;

pub fn adjusted_lock_offset(offset: Vec2, rotation: glam::Quat, moved: glam::Vec3, adjusts: bool) -> Vec2 {
    if !adjusts {
        return Vec2::ZERO;
    }

    let in_view = rotation.inverse() * moved;

    offset - Vec2::new(in_view.x, in_view.y)
}
