use std::collections::BTreeMap;

use glam::Vec3;
use melyth_action_values::curves::geometry::CurvesGeometry;
use melyth_action_values::grease_pencil::generate_modifier::DashSettings;
use melyth_action_values::grease_pencil::generate_modifier::SubdivisionSettings;
use melyth_action_values::grease_pencil::generate_modifier::SubdivisionType;
use melyth_action_values::grease_pencil::generate_modifier::TimeMode;
use melyth_action_values::grease_pencil::generate_modifier::TimeSettings;
use melyth_grease_pencil::data::frame::GreasePencilFrame;
use melyth_grease_pencil_core::stroke_attributes::set_positions;
use melyth_nodes::grease_pencil_modifiers::generate_modifiers::dashed_strokes;
use melyth_nodes::grease_pencil_modifiers::generate_modifiers::subdivided_strokes;
use melyth_nodes::grease_pencil_modifiers::reference_hashes::halton_3d;
use melyth_nodes::grease_pencil_modifiers::reference_hashes::hash_string;
use melyth_nodes::grease_pencil_modifiers::reference_hashes::noise_table;
use melyth_nodes::grease_pencil_modifiers::reference_hashes::radical_inverse;
use melyth_nodes::grease_pencil_modifiers::reference_hashes::seeded_by_names;
use melyth_nodes::grease_pencil_modifiers::time_modifier::retimed_frames;

const TOLERANCE: f64 = 1e-12;

fn line_stroke(point_count: usize) -> CurvesGeometry {
    let mut strokes = CurvesGeometry::from_sizes(&[point_count]);
    let positions: Vec<Vec3> = (0..point_count).map(|index| Vec3::new(index as f32, 0.0, 0.0)).collect();

    set_positions(&mut strokes, &positions);

    strokes
}

#[test]
fn simple_subdivision_level_two_cuts_each_segment_three_times() {
    let mut strokes = line_stroke(2);
    let settings =
        SubdivisionSettings { level: 2, subdivision_type: SubdivisionType::Simple, ..SubdivisionSettings::default() };

    subdivided_strokes(&mut strokes, &settings, &[true]);

    assert_eq!(strokes.point_count(), 5);
    assert!((strokes.positions()[2].x - 0.5).abs() < 1e-6);
}

#[test]
fn dash_splits_a_long_stroke_into_several_short_strokes() {
    let mut strokes = line_stroke(12);

    dashed_strokes(&mut strokes, &DashSettings::default(), &[true]);

    assert!(strokes.curve_count() > 1);
    assert!((0..strokes.curve_count()).all(|curve| strokes.points_of(curve).len() <= 3));
}

#[test]
fn time_fix_mode_holds_the_drawing_of_the_offset_frame() {
    let mut frames = BTreeMap::new();

    frames.insert(1, GreasePencilFrame::with_drawing(0));
    frames.insert(5, GreasePencilFrame::with_drawing(1));

    let settings = TimeSettings { mode: TimeMode::Fix, offset: 5, ..TimeSettings::default() };
    let retimed = retimed_frames(&frames, &settings, (1, 10), 3);

    assert!(retimed.values().any(|frame| frame.drawing == Some(1)));
    assert!(retimed.values().all(|frame| frame.drawing != Some(0)));
}

#[test]
fn reference_hashes_match_hand_computed_values() {
    assert_eq!(hash_string("ab"), 97 * 37 + 98);
    assert!((radical_inverse(2, 1) - 0.5).abs() < TOLERANCE);
    assert!((radical_inverse(2, 3) - 0.75).abs() < TOLERANCE);

    let halton = halton_3d(1);

    assert!((halton[1] - 1.0 / 3.0).abs() < TOLERANCE);
    assert!((halton[2] - 1.0 / 7.0).abs() < TOLERANCE);
    assert_eq!(seeded_by_names(1, "", ""), 1);
}

#[test]
fn noise_tables_are_deterministic_and_in_unit_range() {
    let first = noise_table(16, 0, 7);
    let second = noise_table(16, 0, 7);

    assert_eq!(first, second);
    assert!(first.iter().all(|sample| (0.0..=1.0).contains(sample)));
}
