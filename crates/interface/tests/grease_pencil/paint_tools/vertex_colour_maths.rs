use glam::{Vec3, Vec4};
use melyth_grease_pencil::painting::vertex_color_operators::brightness_contrast_gain_offset;
use melyth_grease_pencil::painting::vertex_color_operators::color_mixed_toward;
use melyth_grease_pencil::painting::vertex_color_operators::color_with_gain_offset;
use melyth_grease_pencil::painting::vertex_color_operators::color_with_hue_saturation_value;
use melyth_grease_pencil::painting::vertex_color_operators::color_with_inverted_rgb;

const TOLERANCE: f32 = 1e-5;

#[test]
fn positive_contrast_gives_the_streidt_gain_and_offset() {
    let (gain, offset) = brightness_contrast_gain_offset(0.0, 0.5);

    assert!(
        (gain - 2.0).abs() < TOLERANCE && (offset + 0.5).abs() < TOLERANCE,
        "contrast 0.5 gives delta 0.25, gain 1/(1 - 2*delta) = 2 and offset gain*(brightness - delta) = -0.5 (grease_pencil_vertex_paint.cc:110-120), within {TOLERANCE}"
    );
}

#[test]
fn negative_contrast_takes_the_other_branch_of_the_streidt_formula() {
    let (gain, offset) = brightness_contrast_gain_offset(0.0, -0.5);

    assert!(
        (gain - 0.5).abs() < TOLERANCE && (offset - 0.25).abs() < TOLERANCE,
        "contrast -0.5 gives delta 0.25, gain max(1 - 2*delta, 0) = 0.5 and offset gain*brightness + delta = 0.25 (grease_pencil_vertex_paint.cc:121-126), within {TOLERANCE}"
    );
}

#[test]
fn a_gain_and_offset_keep_the_colours_alpha() {
    let changed = color_with_gain_offset(Vec4::new(0.25, 0.5, 0.75, 0.6), 2.0, -0.1);

    assert!(
        (changed - Vec4::new(0.4, 0.9, 1.4, 0.6)).length() < TOLERANCE,
        "rgb * gain + offset with alpha untouched (grease_pencil_vertex_paint.cc:139-144), within {TOLERANCE}"
    );
}

#[test]
fn a_hue_above_one_half_wraps_back_into_zero_to_one() {
    let changed = color_with_hue_saturation_value(Vec4::new(1.0, 0.0, 0.0, 1.0), Vec3::new(1.0, 1.0, 1.0));

    assert!(
        changed.x < TOLERANCE && (changed.y - 1.0).abs() < 1e-3 && (changed.z - 1.0).abs() < 1e-3,
        "red at h 1.0 shifts by +0.5 and wraps to cyan (grease_pencil_vertex_paint.cc:200-212), within 1e-3; got {changed}"
    );
}

#[test]
fn no_saturation_leaves_a_grey_of_the_value() {
    let changed = color_with_hue_saturation_value(Vec4::new(0.2, 0.4, 0.8, 1.0), Vec3::new(0.5, 0.0, 1.0));

    assert!(
        (changed.x - changed.y).abs() < TOLERANCE && (changed.y - changed.z).abs() < TOLERANCE,
        "saturation * 0 leaves red, green and blue equal (grease_pencil_vertex_paint.cc:208-209), within {TOLERANCE}"
    );
}

#[test]
fn inverting_a_colour_keeps_its_alpha() {
    let changed = color_with_inverted_rgb(Vec4::new(0.25, 0.5, 1.0, 0.3));

    assert!(
        (changed - Vec4::new(0.75, 0.5, 0.0, 0.3)).length() < TOLERANCE,
        "1 - rgb with alpha kept (grease_pencil_vertex_paint.cc:276-278), within {TOLERANCE}"
    );
}

#[test]
fn mixing_toward_the_brush_colour_at_half_takes_the_midpoint() {
    let changed = color_mixed_toward(Vec4::ZERO, Vec4::new(1.0, 0.5, 0.0, 1.0), 0.5);

    assert!(
        (changed - Vec4::new(0.5, 0.25, 0.0, 0.5)).length() < TOLERANCE,
        "math::interpolate mixes every channel, alpha included (grease_pencil_vertex_paint.cc:430-431), within {TOLERANCE}"
    );
}
