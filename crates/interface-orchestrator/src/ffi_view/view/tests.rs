use glam::{Quat, Vec2, Vec3};

use super::cycled_after::adjusted_lock_offset;

#[test]
fn a_locked_view_keeps_its_place_when_the_cursor_moves_with_lock_adjust_and_follows_it_without() {
    let turned = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let (offset, moved) = (Vec2::new(0.5, 0.0), Vec3::new(1.0, 0.0, 3.0));
    let kept = adjusted_lock_offset(offset, turned, moved, true);
    let target_shift = moved + turned * Vec3::new(kept.x, kept.y, 0.0) - turned * Vec3::new(offset.x, offset.y, 0.0);
    let in_view = turned.inverse() * target_shift;

    assert!(in_view.truncate().length() < 1e-6, "the view moved by {in_view} across the screen");
    assert_eq!(adjusted_lock_offset(offset, turned, moved, false), Vec2::ZERO);
}
