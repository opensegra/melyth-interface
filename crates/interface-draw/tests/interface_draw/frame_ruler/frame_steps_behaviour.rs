use melyth_interface_draw::frame_ruler::frame_steps::{major_step_frames, minor_step_frames};

#[test]
fn major_steps_follow_the_frame_rate() {
    assert_eq!(major_step_frames(24, 1.0, 45.0), 48);
    assert_eq!(major_step_frames(24, 5.0, 45.0), 12);
    assert_eq!(major_step_frames(24, 30.0, 45.0), 2);
    assert_eq!(major_step_frames(24, 0.0, 45.0), 1);
}

#[test]
fn minor_steps_divide_the_major_step() {
    assert_eq!(minor_step_frames(12), Some(6));
    assert_eq!(minor_step_frames(10), Some(2));
    assert_eq!(minor_step_frames(1), None);
}
