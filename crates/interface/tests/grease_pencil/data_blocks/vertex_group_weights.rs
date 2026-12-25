use melyth_action_values::curves::geometry::CurvesGeometry;
use melyth_grease_pencil::data::drawing::Drawing;
use melyth_grease_pencil::data::vertex_group_weights::{
    NO_ACTIVE_WEIGHT, WeightNormalizing, active_group_weight_per_point, assigned_points, divide_group_weights,
    group_weight_maximum, invert_group_weights, normalize_point_weights,
};

const TOLERANCE: f32 = 1e-6;

fn three_point_drawing() -> Drawing {
    Drawing::new(CurvesGeometry::from_sizes(&[3]))
}

#[test]
fn only_the_points_with_a_weight_in_the_group_are_assigned_to_it() {
    let mut drawing = three_point_drawing();

    drawing.set_weights("Group", &[0.5, 0.0, 0.25]);

    assert_eq!(
        assigned_points(&drawing, "Group"),
        vec![true, false, true],
        "set_weights records only the points with a weight above zero, as the reference's deform verts do"
    );
}

#[test]
fn inverting_a_group_leaves_the_points_with_no_weight_in_it_alone() {
    let mut drawing = three_point_drawing();

    drawing.set_weights("Group", &[0.25, 0.0, 1.0]);

    assert!(invert_group_weights(&mut drawing, "Group"));

    let weights = drawing.weights_of("Group");

    assert!(
        (weights[0] - 0.75).abs() < TOLERANCE && (weights[2] - 0.0).abs() < TOLERANCE,
        "an assigned weight becomes 1 - w, within {TOLERANCE}"
    );
    assert!(
        (weights[1] - 0.0).abs() < TOLERANCE,
        "the unassigned point keeps no weight; the reference writes 1 - 0 = 1 onto it at grease_pencil_weight_paint.cc:664-672, the defect D-7964 records"
    );
}

#[test]
fn inverting_a_group_the_drawing_does_not_use_changes_nothing() {
    let mut drawing = three_point_drawing();

    assert!(!invert_group_weights(&mut drawing, "Group"), "the reference skips a drawing without the group");
}

#[test]
fn the_groups_maximum_weight_is_read_only_from_its_own_entries() {
    let mut drawing = three_point_drawing();

    drawing.set_weights("Group", &[0.4, 0.0, 0.2]);
    drawing.set_weights("Other", &[0.9, 0.0, 0.0]);

    assert_eq!(group_weight_maximum(&drawing, "Group").map(|found| (found * 1e6).round()), Some(400_000.0));
    assert_eq!(group_weight_maximum(&drawing, "Missing"), None, "a group the drawing does not use has no maximum");
}

#[test]
fn dividing_a_group_by_its_maximum_normalizes_it_to_one() {
    let mut drawing = three_point_drawing();

    drawing.set_weights("Group", &[0.4, 0.0, 0.2]);

    assert!(divide_group_weights(&mut drawing, "Group", 0.4));

    let weights = drawing.weights_of("Group");

    assert!(
        (weights[0] - 1.0).abs() < TOLERANCE && (weights[2] - 0.5).abs() < TOLERANCE,
        "each weight is divided by the frame's greatest (grease_pencil_weight_paint.cc:846-860), within {TOLERANCE}"
    );
}

#[test]
fn normalizing_a_point_scales_the_unlocked_weights_to_fill_what_the_locked_leave() {
    let mut drawing = three_point_drawing();

    drawing.set_weights("Locked", &[0.2, 0.0, 0.0]);
    drawing.set_weights("Free", &[0.2, 0.0, 0.0]);

    let normalizing = WeightNormalizing {
        groups: vec!["Locked".to_owned(), "Free".to_owned()],
        locked: vec![true, false],
        bone_deformed: vec![true, true],
    };

    normalize_point_weights(&mut drawing, 0, None, &normalizing);

    assert!(
        (drawing.weights_of("Locked")[0] - 0.2).abs() < TOLERANCE
            && (drawing.weights_of("Free")[0] - 0.8).abs() < TOLERANCE,
        "the locked weight stays and the unlocked one takes (1 - sum_locked) / sum_unlocked (grease_pencil_weight_paint.cc:153-166), within {TOLERANCE}"
    );
}

#[test]
fn normalizing_a_point_whose_locked_weights_already_fill_it_zeroes_the_rest() {
    let mut drawing = three_point_drawing();

    drawing.set_weights("Locked", &[1.0, 0.0, 0.0]);
    drawing.set_weights("Free", &[0.5, 0.0, 0.0]);

    let normalizing = WeightNormalizing {
        groups: vec!["Locked".to_owned(), "Free".to_owned()],
        locked: vec![true, false],
        bone_deformed: vec![true, true],
    };

    normalize_point_weights(&mut drawing, 0, None, &normalizing);

    assert!(
        (drawing.weights_of("Free")[0] - 0.0).abs() < TOLERANCE,
        "locked weights at or above 1 - 1e-6 zero the weights the operator may touch (grease_pencil_weight_paint.cc:137-149), within {TOLERANCE}"
    );
}

#[test]
fn the_active_group_is_held_still_on_the_first_pass() {
    let mut drawing = three_point_drawing();

    drawing.set_weights("Active", &[0.25, 0.0, 0.0]);
    drawing.set_weights("Other", &[0.25, 0.0, 0.0]);

    let normalizing = WeightNormalizing {
        groups: vec!["Active".to_owned(), "Other".to_owned()],
        locked: vec![false, false],
        bone_deformed: vec![true, true],
    };

    normalize_point_weights(&mut drawing, 0, Some("Active"), &normalizing);

    assert!(
        (drawing.weights_of("Active")[0] - 0.25).abs() < TOLERANCE
            && (drawing.weights_of("Other")[0] - 0.75).abs() < TOLERANCE,
        "Lock Active treats the active group as locked for the first pass (grease_pencil_weight_paint.cc:185-199), within {TOLERANCE}"
    );
}

#[test]
fn a_point_with_no_entry_in_a_group_that_exists_weighs_nothing_rather_than_naming_no_group() {
    let mut drawing = three_point_drawing();

    drawing.set_weights("Group", &[0.0, 0.5, 1.0]);

    let weighed = active_group_weight_per_point(&drawing, Some("Group"));

    assert_eq!(weighed, vec![0.0, 0.5, 1.0], "an unstored zero reads as zero, the way the reference materialises it");

    let unknown = active_group_weight_per_point(&drawing, Some("Other"));

    assert_eq!(unknown, vec![NO_ACTIVE_WEIGHT; 3], "only a group that is not there names no active weight");
    assert_eq!(active_group_weight_per_point(&drawing, None), vec![NO_ACTIVE_WEIGHT; 3]);
}
