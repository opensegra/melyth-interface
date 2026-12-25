use glam::{Mat3, Mat4, Vec2, Vec3};
use melyth_action_values::grease_pencil::brush::GreasePencilBrushSettings;
use melyth_action_values::grease_pencil::paint_tool::GreasePencilPaintToolSettings;
use melyth_action_values::sculpt_paint::brush::Brush;
use melyth_grease_pencil::painting::brush_influence::BrushInfluence;
use melyth_grease_pencil::painting::brush_influence::InputSample;
use melyth_grease_pencil::painting::drawing_placement::DrawingPlacement;
use melyth_grease_pencil::painting::drawn_stroke::PaintStrokeSetup;
use melyth_grease_pencil::painting::paint_operation::PaintOperation;
use melyth_grease_pencil::painting::screen_view::pixels_of_points;
use melyth_grease_pencil::painting::sculpt_brushes::DeltaProjection;
use melyth_grease_pencil::painting::sculpt_brushes::SculptStrokeStep;
use melyth_grease_pencil::painting::sculpt_brushes::SculptTarget;
use melyth_grease_pencil::painting::sculpt_brushes::thickness_sculpt;
use melyth_grease_pencil_core::stroke_attributes;

use crate::front_view;
use melyth_action_values::curves::geometry::CurvesGeometry;

const TOLERANCE: f32 = 1e-4;

pub fn test_brush() -> Brush {
    let mut brush = Brush::default();

    brush.common.size = 40;
    brush.common.strength = 1.0;
    brush.common.use_pressure_size = false;
    brush.common.use_pressure_strength = false;

    brush
}

pub fn plain_settings() -> GreasePencilBrushSettings {
    GreasePencilBrushSettings {
        use_settings_random: false,
        use_settings_stabilizer: false,
        pen_jitter: 0.0,
        active_smooth_factor: 0.0,
        ..GreasePencilBrushSettings::default()
    }
}

pub fn horizontal_stroke(point_count: usize) -> CurvesGeometry {
    let mut strokes = stroke_attributes::new_strokes(&[point_count]);
    let step = 1.0 / (point_count - 1) as f32;
    let positions: Vec<Vec3> = (0..point_count).map(|index| Vec3::new(-0.5 + step * index as f32, 0.0, 0.0)).collect();

    stroke_attributes::set_positions(&mut strokes, &positions);

    strokes
}

fn drawn_positions(from_pixels: Vec2, to_pixels: Vec2) -> Vec<Vec3> {
    let tool = GreasePencilPaintToolSettings::default();
    let placement =
        DrawingPlacement::from_tool_settings(front_view(), Mat4::IDENTITY, &tool, (Vec3::ZERO, Mat3::IDENTITY));
    let setup = PaintStrokeSetup {
        brush: test_brush(),
        settings: plain_settings(),
        tool,
        placement,
        material_index: 0,
        use_vertex_color: false,
        seed: 7,
        fill_guides: false,
    };
    let mut operation = PaintOperation::new(setup);

    operation.begin(InputSample::at(from_pixels, 1.0));
    operation.extend(InputSample::at(from_pixels.lerp(to_pixels, 0.5), 1.0), 0.0);
    operation.extend(InputSample::at(to_pixels, 1.0), 0.0);

    operation.finish().positions
}

#[test]
fn a_straight_drag_lands_on_the_view_plane_through_the_origin() {
    let positions = drawn_positions(Vec2::new(50.0, 100.0), Vec2::new(150.0, 100.0));

    assert!(positions.len() >= 3);
    assert!((positions[0].x + 0.5).abs() < TOLERANCE);
    assert!(positions.iter().all(|point| point.y.abs() < TOLERANCE && point.z.abs() < TOLERANCE));
    assert!(positions.windows(2).all(|pair| pair[1].x >= pair[0].x - TOLERANCE));
}

#[test]
fn a_longer_drag_places_more_points_at_the_same_spacing() {
    let short = drawn_positions(Vec2::new(50.0, 100.0), Vec2::new(100.0, 100.0));
    let long = drawn_positions(Vec2::new(50.0, 100.0), Vec2::new(150.0, 100.0));

    assert!(long.len() > short.len());
}

#[test]
fn the_thickness_brush_thickens_only_points_under_it() {
    let mut strokes = horizontal_stroke(3);
    let brush = test_brush();
    let settings = plain_settings();
    let influence = BrushInfluence::of(&brush, &settings);
    let mut target = SculptTarget {
        strokes: &mut strokes,
        mask: vec![true; 3],
        multi_frame_falloff: 1.0,
        projection: DeltaProjection::new(front_view(), Mat4::IDENTITY, Vec3::NEG_Y),
    };
    let step = SculptStrokeStep {
        sample: InputSample::at(Vec2::new(100.0, 100.0), 1.0),
        previous_mouse_pixels: Vec2::new(100.0, 100.0),
        inverted: false,
        seed: 1,
    };

    thickness_sculpt(&mut target, &influence, &step);

    let radii = stroke_attributes::floats_or_default(&strokes, stroke_attributes::RADIUS);

    assert!(radii[1] > stroke_attributes::DEFAULT_RADIUS);
    assert!((radii[0] - stroke_attributes::DEFAULT_RADIUS).abs() < 1e-7);
    assert!((radii[2] - stroke_attributes::DEFAULT_RADIUS).abs() < 1e-7);
}

#[test]
fn the_front_view_maps_the_origin_to_the_centre_pixel() {
    let pixels = pixels_of_points(&front_view(), Mat4::IDENTITY, &[Vec3::ZERO, Vec3::new(0.5, 0.0, 0.5)]);

    assert!(pixels[0].distance(Vec2::new(100.0, 100.0)) < 1e-3);
    assert!(pixels[1].distance(Vec2::new(150.0, 50.0)) < 1e-3);
}
