use glam::{Mat4, Vec2, Vec3, Vec4};
use melyth_action_values::grease_pencil::brush::EraserMode;
use melyth_action_values::grease_pencil::brush::VertexPaintTarget;
use melyth_grease_pencil::data::drawing::Drawing;
use melyth_grease_pencil::painting::brush_influence::BrushInfluence;
use melyth_grease_pencil::painting::brush_influence::InputSample;
use melyth_grease_pencil::painting::screen_view::pixels_of_points;
use melyth_grease_pencil::painting::stroke_eraser::EraserSample;
use melyth_grease_pencil::painting::stroke_eraser::hard_erased;
use melyth_grease_pencil::painting::stroke_eraser::soft_erased;
use melyth_grease_pencil::painting::stroke_eraser::stroke_erased;
use melyth_grease_pencil::painting::vertex_paint_brushes::VertexTarget;
use melyth_grease_pencil::painting::vertex_paint_brushes::vertex_replace;
use melyth_grease_pencil::painting::weight_paint_brushes::WeightBrushKind;
use melyth_grease_pencil::painting::weight_paint_brushes::WeightStep;
use melyth_grease_pencil::painting::weight_paint_brushes::WeightStroke;
use melyth_grease_pencil::painting::weight_paint_brushes::WeightTarget;
use melyth_grease_pencil::painting::weight_paint_brushes::apply_weight_step;
use melyth_grease_pencil_core::stroke_attributes;

use crate::drawing_and_sculpting::{horizontal_stroke, plain_settings, test_brush};
use crate::front_view;

fn centre_sample(mode: EraserMode) -> EraserSample {
    EraserSample { mouse_pixels: Vec2::new(100.0, 100.0), radius_pixels: 15.0, strength: 1.0, mode, keep_caps: false }
}

#[test]
fn the_hard_eraser_splits_a_stroke_through_its_middle() {
    let strokes = horizontal_stroke(11);
    let screen = pixels_of_points(&front_view(), Mat4::IDENTITY, strokes.positions());

    let erased = hard_erased(&strokes, &screen, &centre_sample(EraserMode::Hard), &[]);

    assert_eq!(erased.curve_count(), 2);
    assert!(erased.positions().iter().all(|point| point.x.abs() > 0.1 - 1e-4));
}

#[test]
fn the_stroke_eraser_removes_the_whole_touched_stroke() {
    let strokes = horizontal_stroke(11);
    let screen = pixels_of_points(&front_view(), Mat4::IDENTITY, strokes.positions());

    let erased = stroke_erased(&strokes, &screen, &centre_sample(EraserMode::Stroke), &[]);

    assert_eq!(erased.map(|found| found.curve_count()), Some(0));
}

#[test]
fn the_stroke_eraser_leaves_strokes_it_misses() {
    let strokes = horizontal_stroke(11);
    let screen = pixels_of_points(&front_view(), Mat4::IDENTITY, strokes.positions());
    let mut sample = centre_sample(EraserMode::Stroke);

    sample.mouse_pixels = Vec2::new(100.0, 20.0);

    assert!(stroke_erased(&strokes, &screen, &sample, &[]).is_none());
}

#[test]
fn the_soft_eraser_lowers_opacity_under_its_centre() {
    let strokes = horizontal_stroke(11);
    let screen = pixels_of_points(&front_view(), Mat4::IDENTITY, strokes.positions());
    let brush = test_brush();
    let settings = plain_settings();
    let influence = BrushInfluence::of(&brush, &settings);

    let erased = soft_erased(&strokes, &screen, &centre_sample(EraserMode::Soft), &influence, &[]);

    let opacities = stroke_attributes::floats_or_default(&erased, stroke_attributes::OPACITY);

    assert!(opacities.iter().any(|opacity| *opacity < 1.0));
}

#[test]
fn replacing_a_fill_colour_keeps_its_alpha() {
    let mut strokes = stroke_attributes::new_strokes(&[4]);
    let corners =
        [Vec3::new(-0.2, 0.0, -0.2), Vec3::new(0.2, 0.0, -0.2), Vec3::new(0.2, 0.0, 0.2), Vec3::new(-0.2, 0.0, 0.2)];

    stroke_attributes::set_positions(&mut strokes, &corners);
    stroke_attributes::set_flags(&mut strokes, stroke_attributes::CYCLIC, vec![true]);
    stroke_attributes::set_colors(&mut strokes, stroke_attributes::FILL_COLOR, vec![Vec4::new(1.0, 0.0, 0.0, 1.0)]);

    let screen = pixels_of_points(&front_view(), Mat4::IDENTITY, &corners);
    let brush = test_brush();
    let mut settings = plain_settings();

    settings.vertex_mode = VertexPaintTarget::Fill;

    let influence = BrushInfluence::of(&brush, &settings);
    let mut target = VertexTarget {
        strokes: &mut strokes,
        screen,
        point_mask: vec![true; 4],
        multi_frame_falloff: 1.0,
        radii_pixels: vec![1.0; 4],
    };

    vertex_replace(&mut target, &influence, &InputSample::at(Vec2::new(100.0, 100.0), 1.0), Vec3::new(0.0, 0.0, 1.0));

    let fills = stroke_attributes::colors_or_default(&strokes, stroke_attributes::FILL_COLOR);

    assert!(fills[0].distance(Vec4::new(0.0, 0.0, 1.0, 1.0)) < 1e-6);
}

#[test]
fn the_weight_draw_brush_paints_the_point_under_it() {
    let mut drawing = Drawing::new(horizontal_stroke(3));
    let screen = pixels_of_points(&front_view(), Mat4::IDENTITY, drawing.strokes().positions());
    let brush = test_brush();
    let settings = plain_settings();
    let influence = BrushInfluence::of(&brush, &settings);
    let mut stroke = WeightStroke::new(WeightBrushKind::Draw, Vec2::new(100.0, 100.0));
    let step = WeightStep { sample: InputSample::at(Vec2::new(100.0, 100.0), 1.0), brush_weight: 1.0, invert: false };

    {
        let mut targets = [WeightTarget {
            drawing: &mut drawing,
            group: "Group".to_owned(),
            screen,
            read_only: vec![false; 3],
            multi_frame_falloff: 1.0,
            touched: vec![false; 3],
            normalizing: None,
        }];
        apply_weight_step(&mut stroke, &mut targets, &influence, &step);
    }

    let weights = drawing.weights_of("Group");

    assert!(weights[1] > 0.0);
    assert!(drawing.strokes().attributes.get("Group").is_none());
    assert!(weights[0].abs() < 1e-7 && weights[2].abs() < 1e-7);
}
