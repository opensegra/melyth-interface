use glam::Vec3;
use melyth_foundation::mesh::AttributeDomain;
use melyth_foundation::mesh::AttributeType;
use melyth_foundation::mesh::AttributeValues;
use melyth_geometry::curve_curves_core::copy_curve_selection;
use melyth_geometry::curve_curves_core::copy_point_selection;
use melyth_geometry::curve_curves_core::curves_geometry::CurvesGeometryRules;
use melyth_grease_pencil::data::drawing::DEFORM_SOURCE;
use melyth_grease_pencil::data::drawing::Drawing;
use melyth_grease_pencil_core::stroke_attributes::{new_strokes, set_positions};

#[test]
fn deform_weights_follow_their_points_through_an_edit() {
    let mut strokes = new_strokes(&[3]);

    set_positions(&mut strokes, &[Vec3::ZERO, Vec3::X, Vec3::Y]);

    let mut drawing = Drawing::new(strokes);

    drawing.set_weights("Group", &[0.1, 0.5, 0.9]);

    let mut edited = drawing.strokes_with_deform_sources();
    let kept = copy_point_selection(&edited, &[true, false, true]);

    edited = kept;
    drawing.replace_strokes(edited);

    assert_eq!(drawing.weights_of("Group"), vec![0.1, 0.9]);
    assert!(drawing.strokes().attributes.get(DEFORM_SOURCE).is_none());
}

#[test]
fn points_added_by_an_edit_start_unweighted_unless_a_weight_is_asked_for() {
    let mut strokes = new_strokes(&[2]);

    set_positions(&mut strokes, &[Vec3::ZERO, Vec3::X]);

    let mut drawing = Drawing::new(strokes);

    drawing.set_weights("Group", &[0.4, 0.6]);

    let mut joined = new_strokes(&[2, 2]);

    set_positions(&mut joined, &[Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z]);
    joined.ensure(DEFORM_SOURCE, AttributeDomain::Point, AttributeType::Int, 4).values =
        AttributeValues::Int(vec![1, 2, 0, 0]);

    assert_eq!(Drawing::created_points(&joined), vec![false, false, true, true]);

    let mut weighted = drawing.clone();

    drawing.replace_strokes(joined.clone());
    weighted.replace_strokes_weighting_created(joined, Some("Group"), 1.0);

    assert_eq!(drawing.weights_of("Group"), vec![0.4, 0.6, 0.0, 0.0]);
    assert_eq!(weighted.weights_of("Group"), vec![0.4, 0.6, 1.0, 1.0]);
}

#[test]
fn strokes_moved_to_another_drawing_carry_their_weights() {
    let mut strokes = new_strokes(&[2, 1]);

    set_positions(&mut strokes, &[Vec3::ZERO, Vec3::X, Vec3::Y]);

    let mut source = Drawing::new(strokes);

    source.set_weights("Group", &[0.2, 0.8, 0.5]);

    let mut taken = copy_curve_selection(&source.strokes_with_deform_sources(), &[false, true]);
    let carried = source.carried_weights(&taken);
    let mut destination = Drawing::default();

    Drawing::mark_created(&mut taken);
    destination.replace_strokes_carrying(taken, &carried);

    assert_eq!(destination.weights_of("Group"), vec![0.5]);
    assert_eq!(destination.vertex_group_names, vec!["Group".to_owned()]);
}
