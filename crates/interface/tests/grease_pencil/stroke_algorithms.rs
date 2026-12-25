use glam::{Mat4, Vec2, Vec3};
use melyth_action_values::curves::geometry::CurvesGeometry;
use melyth_action_values::grease_pencil::choices::DissolveMode;
use melyth_action_values::grease_pencil::choices::SimplifyMode;
use melyth_geometry::curve_curves_core::curves_geometry::CurvesGeometryRules;
use melyth_grease_pencil::data::drawing::Drawing;
use melyth_grease_pencil::editing::object_templates::GreasePencilTemplate;
use melyth_grease_pencil::editing::stroke_editing::dissolved;
use melyth_grease_pencil::editing::stroke_editing::extruded;
use melyth_grease_pencil::editing::stroke_editing::removed_points_and_split;
use melyth_grease_pencil::editing::stroke_outline::StrokeOutlineSettings;
use melyth_grease_pencil::editing::stroke_outline::outline_curves;
use melyth_grease_pencil::editing::stroke_primitives::PrimitiveShape;
use melyth_grease_pencil::editing::stroke_primitives::PrimitiveType;
use melyth_grease_pencil::editing::stroke_primitives::default_control_points;
use melyth_grease_pencil::editing::stroke_primitives::primitive_positions;
use melyth_grease_pencil::editing::stroke_selection::point_selection;
use melyth_grease_pencil::editing::stroke_selection::select_alternate;
use melyth_grease_pencil::editing::stroke_selection::select_less;
use melyth_grease_pencil::editing::stroke_selection::select_more;
use melyth_grease_pencil::editing::stroke_simplify::StrokeSimplifySettings;
use melyth_grease_pencil::editing::stroke_simplify::adaptive_points_to_delete;
use melyth_grease_pencil::editing::stroke_simplify::simplified;
use melyth_grease_pencil::editing::stroke_smoothing::gaussian_blur;
use melyth_grease_pencil::editing::stroke_segments::ScreenDrawing;
use melyth_grease_pencil::editing::stroke_subdividing::subdivided_strokes;
use melyth_grease_pencil::editing::stroke_trim::trimmed_by_lasso;
use melyth_grease_pencil_core::stroke_attributes::{
    CYCLIC, RADIUS, SELECTION, floats_or_default, new_strokes, set_flags, set_floats, set_positions,
};

fn line(count: usize) -> CurvesGeometry {
    let mut strokes = new_strokes(&[count]);
    let positions: Vec<Vec3> =
        (0..count).map(|index| Vec3::new(index as f32 * 0.1, (index as f32 * 0.7).sin() * 0.05, 0.0)).collect();

    set_positions(&mut strokes, &positions);
    set_floats(&mut strokes, RADIUS, vec![0.01; count]);

    strokes
}

fn with_selection(mut strokes: CurvesGeometry, selection: &[bool]) -> CurvesGeometry {
    set_flags(&mut strokes, SELECTION, selection.to_vec());

    strokes
}

#[test]
fn fixed_simplify_keeps_every_second_point_and_the_last() {
    let strokes = line(7);
    let settings = StrokeSimplifySettings::default();
    let made = simplified(&strokes, &[true], &settings).unwrap_or_default();

    assert_eq!(made.point_count(), 4, "points 0, 2, 4 and 6");
    assert_eq!(made.positions()[3], strokes.positions()[6]);
}

#[test]
fn adaptive_simplify_drops_collinear_points_within_epsilon() {
    let positions: Vec<Vec3> = (0..5).map(|index| Vec3::new(index as f32, 0.0, 0.0)).collect();
    let deleted = adaptive_points_to_delete(&positions, false, 0.01);

    assert_eq!(deleted, vec![false, true, true, true, false]);

    let strokes = line(20);
    let settings =
        StrokeSimplifySettings { mode: SimplifyMode::Adaptive, factor: 1.0, ..StrokeSimplifySettings::default() };

    assert_eq!(simplified(&strokes, &[true], &settings).map(|made| made.point_count()), Some(2));
}

#[test]
fn sample_simplify_resamples_by_length() {
    let mut strokes = new_strokes(&[2]);

    set_positions(&mut strokes, &[Vec3::ZERO, Vec3::X]);

    let settings =
        StrokeSimplifySettings { mode: SimplifyMode::Sample, length: 0.25, ..StrokeSimplifySettings::default() };

    assert_eq!(simplified(&strokes, &[true], &settings).map(|made| made.point_count()), Some(5));
}

#[test]
fn gaussian_blur_keeps_ends_and_flattens_a_spike_within_tolerance() {
    let source = vec![0.0f32, 0.0, 1.0, 0.0, 0.0];
    let blurred = gaussian_blur(&source, 10, &[1.0; 5], false, false, false);

    assert_eq!(blurred[0], 0.0);
    assert_eq!(blurred[4], 0.0);
    assert!(blurred[2] < 0.5, "the spike drops: {}", blurred[2]);
    assert!((blurred[1] - blurred[3]).abs() < 1e-6, "symmetric within 1e-6");
}

#[test]
fn subdividing_between_selected_points_adds_one_point_per_selected_segment() {
    let strokes = with_selection(line(4), &[true, true, true, false]);
    let selection = vec![true, true, true, false];
    let made = subdivided_strokes(&strokes, &[true], &selection, 1, true);

    assert_eq!(made.point_count(), 6);
    assert!((made.positions()[1] - (strokes.positions()[0] + strokes.positions()[1]) * 0.5).length() < 1e-6);
}

#[test]
fn deleting_an_inner_point_splits_the_stroke() {
    let strokes = line(5);
    let made = removed_points_and_split(&strokes, &[false, false, true, false, false]);

    assert_eq!(made.curve_count(), 2);
    assert_eq!(made.point_count(), 4);
}

#[test]
fn deleting_inside_a_cyclic_stroke_opens_it_into_one_stroke() {
    let mut strokes = line(5);

    set_flags(&mut strokes, CYCLIC, vec![true]);

    let made = removed_points_and_split(&strokes, &[false, false, true, false, false]);

    assert_eq!(made.curve_count(), 1);
    assert_eq!(made.cyclic(), vec![false]);
    assert_eq!(made.positions()[0], strokes.positions()[3]);
}

#[test]
fn dissolve_between_keeps_the_unselected_ends() {
    let strokes = line(6);
    let made = dissolved(&strokes, &[false, true, false, false, true, false], DissolveMode::Between);

    assert_eq!(made.point_count(), 4, "points 2 and 3 go");
}

#[test]
fn extruding_an_end_point_extends_the_stroke() {
    let strokes = line(3);
    let made = extruded(&strokes, &[false, false, true]);

    assert_eq!((made.curve_count(), made.point_count()), (1, 4));
}

#[test]
fn select_more_less_and_alternate_follow_the_reference() {
    let mut strokes = with_selection(line(6), &[false, false, true, false, false, false]);

    select_more(&mut strokes);
    assert_eq!(point_selection(&strokes), vec![false, true, true, true, false, false]);

    select_less(&mut strokes);
    assert_eq!(point_selection(&strokes), vec![false, false, true, false, false, false]);

    select_alternate(&mut strokes, false);
    assert_eq!(point_selection(&strokes), vec![true, false, true, false, true, false]);
}

#[test]
fn primitive_point_counts_match_the_reference_defaults() {
    let count = |primitive: PrimitiveType| {
        let shape = PrimitiveShape {
            primitive,
            control_points: default_control_points(primitive, Vec2::ZERO, Vec2::ONE),
            subdivision: primitive.default_subdivision(),
        };

        primitive_positions(&shape).len()
    };

    assert_eq!(count(PrimitiveType::Line), 8);
    assert_eq!(count(PrimitiveType::Arc), 64);
    assert_eq!(count(PrimitiveType::Curve), 64);
    assert_eq!(count(PrimitiveType::Box), 16);
    assert_eq!(count(PrimitiveType::Circle), 96);
}

#[test]
fn an_outline_of_an_open_stroke_is_one_cyclic_curve_with_the_outline_radius() {
    let strokes = line(4);
    let settings = StrokeOutlineSettings {
        corner_subdivisions: 2,
        outline_radius: 0.01,
        outline_offset: -0.01,
        material_index: None,
    };
    let made = outline_curves(&strokes, &[true], Mat4::IDENTITY, &settings);

    assert_eq!(made.curve_count(), 1);
    assert_eq!(made.cyclic(), vec![true]);
    assert!(floats_or_default(&made, RADIUS).iter().all(|radius| (*radius - 0.01).abs() < 1e-7));
}

#[test]
fn the_stroke_and_monkey_templates_carry_the_reference_tables() {
    use melyth_grease_pencil::editing::object_templates::grease_pencil_template;
    use melyth_action_values::grease_pencil::grease_pencil_choices::GreasePencilTemplateKind;

    let stroke = grease_pencil_template(GreasePencilTemplateKind::Stroke, 1.0).unwrap_or_else(|| panic!("tables"));
    let monkey = grease_pencil_template(GreasePencilTemplateKind::Monkey, 1.0).unwrap_or_else(|| panic!("tables"));
    let counts = |template: &GreasePencilTemplate| -> Vec<(usize, usize)> {
        template.layers.iter().map(|layer| (layer.strokes.curve_count(), layer.strokes.point_count())).collect()
    };

    assert_eq!(counts(&stroke), vec![(0, 0), (1, 175)]);
    assert_eq!(counts(&monkey), vec![(13, 700), (15, 516)]);
    assert_eq!(stroke.materials.len(), 6);
    assert_eq!(monkey.materials.len(), 5);
}

#[test]
fn segment_selection_stops_at_a_crossing_stroke() {
    use melyth_grease_pencil::editing::stroke_segments::ScreenDrawing;
    use melyth_grease_pencil::editing::stroke_segments::expanded_to_segments;

    let strokes = new_strokes(&[5, 2]);
    let screen_points = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(10.0, 0.0),
        Vec2::new(20.0, 0.0),
        Vec2::new(30.0, 0.0),
        Vec2::new(40.0, 0.0),
        Vec2::new(15.0, -5.0),
        Vec2::new(15.0, 5.0),
    ];
    let drawings = [ScreenDrawing { strokes: &strokes, screen_points: &screen_points }];
    let mut clicked = vec![false; 7];

    clicked[3] = true;

    let expanded = expanded_to_segments(&drawings, 0, &clicked);

    assert_eq!(&expanded[..5], &[false, false, true, true, true], "from the crossing at x 15 to the end");
}

#[test]
fn bake_frames_follow_the_step_keep_the_end_and_respect_selected_keys() {
    use melyth_grease_pencil::editing::animation_baking::BakeRange;
    use melyth_grease_pencil::editing::animation_baking::baked_frames;

    let range = BakeRange { frame_start: 1, frame_end: 10, step: 4, selected_keyframes: None };

    assert_eq!(baked_frames(&range, 1, 250), vec![1, 5, 9, 10]);

    let only_keys = BakeRange { selected_keyframes: Some(vec![5, 7]), ..range };

    assert_eq!(baked_frames(&only_keys, 1, 250), vec![5]);
}

#[test]
fn surface_reprojection_lands_on_the_hit_offset_toward_the_eye() {
    use melyth_grease_pencil::editing::stroke_placement::ViewRays;
    use melyth_grease_pencil::editing::stroke_placement::surface_rays;
    use melyth_grease_pencil::editing::stroke_placement::surface_reprojected_points;

    let view = ViewRays { view_to_world: Mat4::from_translation(Vec3::new(0.0, 0.0, 10.0)), is_perspective: true };
    let points = [Vec3::new(0.0, 0.0, 5.0)];
    let rays = surface_rays(&points, &[true], &view);
    let moved = surface_reprojected_points(&points, &rays, &[Some(Vec3::ZERO)], 0.5);

    assert!((moved[0] - Vec3::new(0.0, 0.0, 0.5)).length() < 1e-6);
    assert!((view.radius_projection_factor(points[0], moved[0]) - 1.9).abs() < 1e-6);
}

#[test]
fn outline_points_take_the_weights_of_the_points_they_come_from() {
    let mut drawing = Drawing::new(line(4));

    drawing.set_weights("Group", &[0.1, 0.2, 0.3, 0.4]);

    let settings = StrokeOutlineSettings {
        corner_subdivisions: 2,
        outline_radius: 0.01,
        outline_offset: -0.01,
        material_index: None,
    };
    let made = outline_curves(&drawing.strokes_with_deform_sources(), &[true], Mat4::IDENTITY, &settings);

    drawing.replace_strokes(made);

    let weights = drawing.weights_of("Group");

    assert!(weights.iter().all(|weight| [0.1, 0.2, 0.3, 0.4].contains(weight)));
    assert!(weights.contains(&0.1) && weights.contains(&0.4));
}

#[test]
fn the_three_line_art_templates_are_a_blank_object_named_line_art() {
    use melyth_grease_pencil::editing::object_templates::grease_pencil_template;
    use melyth_action_values::grease_pencil::grease_pencil_choices::GreasePencilTemplateKind;

    let kinds = [
        GreasePencilTemplateKind::LineartScene,
        GreasePencilTemplateKind::LineartCollection,
        GreasePencilTemplateKind::LineartObject,
    ];

    for kind in kinds {
        let template = grease_pencil_template(kind, 1.0).unwrap_or_else(|| panic!("a line art template"));

        assert!(kind.is_line_art(), "{kind:?} reads as a line art type");
        assert_eq!(template.object_name, "LineArt");
        assert_eq!(template.layers.len(), 1, "one layer, as create_blank makes");
        assert_eq!(template.layers[0].name, "Layer");
        assert!(template.layers[0].strokes.is_empty(), "a blank keyframe holds no strokes");
        assert_eq!(template.materials.len(), 1, "one black material");
        assert_eq!(template.materials[0].name, "Black");
    }

    assert!(!GreasePencilTemplateKind::Empty.is_line_art());
    assert_eq!(
        grease_pencil_template(GreasePencilTemplateKind::Empty, 1.0).map(|template| template.object_name),
        Some("GPencil")
    );
}

#[test]
fn trimming_the_tail_of_a_two_point_stroke_past_its_crossing_removes_only_that_tail() {
    let mut strokes = new_strokes(&[2, 2]);
    let positions = [
        Vec3::new(100.0, 200.0, 0.0),
        Vec3::new(300.0, 200.0, 0.0),
        Vec3::new(200.0, 100.0, 0.0),
        Vec3::new(200.0, 300.0, 0.0),
    ];

    set_positions(&mut strokes, &positions);
    set_floats(&mut strokes, RADIUS, vec![1.0; positions.len()]);

    let screen_points: Vec<Vec2> = positions.iter().map(|position| position.truncate()).collect();
    let screen = ScreenDrawing { strokes: &strokes, screen_points: &screen_points };
    let lasso = [Vec2::new(250.0, 180.0), Vec2::new(320.0, 180.0), Vec2::new(320.0, 220.0), Vec2::new(250.0, 220.0)];
    let trimmed = trimmed_by_lasso(&screen, &[true, true], &lasso, true)
        .unwrap_or_else(|| panic!("the lasso holds the tail past the crossing, so the trim removes it"));

    let kept = trimmed.positions();

    assert!(kept.iter().all(|position| position.x < 250.0), "the tail past the crossing is gone: {kept:?}");
    assert_eq!(kept.iter().filter(|position| position.x == 200.0).count(), 2, "the crossing stroke stays whole");
}
