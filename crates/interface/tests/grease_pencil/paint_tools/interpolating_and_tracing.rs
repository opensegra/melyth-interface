use glam::{Mat4, Vec3};
use melyth_action_values::curve_mapping::tables::table::EvaluatedCurveMapping;
use melyth_action_values::curves::geometry::CurvesGeometry;
use melyth_action_values::grease_pencil::brush::unit_curve_mapping;
use melyth_geometry::curve_curves_core::curves_geometry::CurvesGeometryRules;
use melyth_grease_pencil::painting::image_trace::Bitmap;
use melyth_grease_pencil::painting::image_trace::decomposed_paths;
use melyth_grease_pencil::painting::image_trace::traced_curves;
use melyth_grease_pencil::painting::stroke_easing::EasingShape;
use melyth_grease_pencil::painting::stroke_easing::eased_factor;
use melyth_grease_pencil::painting::stroke_interpolation::frames_interval;
use melyth_grease_pencil::painting::stroke_interpolation::interactive_factor;
use melyth_grease_pencil::painting::stroke_interpolation::interpolated_curves;
use melyth_grease_pencil::painting::stroke_interpolation::padded_samples;
use melyth_grease_pencil::painting::stroke_interpolation::paired_curves;
use melyth_grease_pencil::painting::stroke_interpolation::sequence_factor;
use melyth_grease_pencil::painting::stroke_interpolation::should_flip;
use melyth_action_values::grease_pencil::grease_pencil_choices::EasingEnd;
use melyth_action_values::grease_pencil::grease_pencil_choices::FlipMode;
use melyth_action_values::grease_pencil::grease_pencil_choices::InterpolationType;
use melyth_action_values::grease_pencil::grease_pencil_choices::TurnPolicy;
use melyth_grease_pencil_core::stroke_attributes;

const TOLERANCE: f32 = 1e-5;

fn line_at_height(height_metres: f32) -> CurvesGeometry {
    let mut strokes = stroke_attributes::new_strokes(&[3]);
    let positions =
        [Vec3::new(-1.0, 0.0, height_metres), Vec3::new(0.0, 0.0, height_metres), Vec3::new(1.0, 0.0, height_metres)];

    stroke_attributes::set_positions(&mut strokes, &positions);

    strokes
}

#[test]
fn halfway_between_two_lines_is_the_middle_line() {
    let from = line_at_height(0.0);
    let to = line_at_height(1.0);
    let pairs = paired_curves(&from, &to, false);

    let between = interpolated_curves(&from, &to, &pairs, 0.5, FlipMode::None);

    assert_eq!(between.curve_count(), 1);
    assert!(between.positions().iter().all(|point| (point.z - 0.5).abs() < TOLERANCE));
}

#[test]
fn reversed_strokes_are_detected_for_flipping() {
    let forward = [Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)];
    let backward = [Vec3::new(1.0, 0.0, 0.1), Vec3::new(-1.0, 0.0, 0.1)];

    assert!(should_flip(&forward, &backward));
    assert!(!should_flip(&forward, &forward));
}

#[test]
fn padded_sampling_yields_the_requested_count() {
    let positions = [Vec3::ZERO, Vec3::X, Vec3::new(2.0, 0.0, 0.0)];

    assert_eq!(padded_samples(&positions, false, 5).len(), 5);
}

#[test]
fn factors_follow_the_surrounding_keys() {
    let keys = [(0, true), (10, true), (20, true)];

    assert_eq!(frames_interval(&keys, 5), Some((0, 10)));
    assert!((sequence_factor((0, 10), 5) - 0.5).abs() < TOLERANCE);
    assert!((interactive_factor(Some((0, 10)), 5) - 0.5).abs() < TOLERANCE);
}

#[test]
fn every_easing_keeps_its_end_points() {
    let custom = EvaluatedCurveMapping::of(&unit_curve_mapping());
    let shape = EasingShape { back: 1.702, amplitude: 0.15, period: 0.15 };
    let kinds = [
        InterpolationType::Linear,
        InterpolationType::Quad,
        InterpolationType::Cubic,
        InterpolationType::Quart,
        InterpolationType::Quint,
        InterpolationType::Sine,
        InterpolationType::Expo,
        InterpolationType::Circ,
        InterpolationType::Bounce,
    ];

    for kind in kinds {
        for end in [EasingEnd::EaseIn, EasingEnd::EaseOut, EasingEnd::EaseInOut] {
            assert!(eased_factor(kind, end, &shape, &custom, 0.0).abs() < 1e-3);
            assert!((eased_factor(kind, end, &shape, &custom, 1.0) - 1.0).abs() < 1e-3);
        }
    }
}

fn square_bitmap() -> Bitmap {
    let mut bitmap = Bitmap::new(8, 8);

    for y in 2..6 {
        for x in 2..6 {
            bitmap.pixels[(y * 8 + x) as usize] = true;
        }
    }

    bitmap
}

#[test]
fn tracing_a_square_gives_one_outer_path() {
    let paths = decomposed_paths(&square_bitmap(), TurnPolicy::Minority, 0);

    assert_eq!(paths.len(), 1);
    assert!(paths[0].is_outer);
}

#[test]
fn a_traced_square_becomes_one_closed_bezier_stroke_inside_its_pixels() {
    let curves = traced_curves(&square_bitmap(), TurnPolicy::Minority, Mat4::IDENTITY, 0);

    assert_eq!(curves.curve_count(), 1);
    assert_eq!(curves.cyclic(), vec![true]);
    assert!(curves.positions().iter().all(|point| point.x >= 2.0 - TOLERANCE && point.x <= 6.0 + TOLERANCE));
}
