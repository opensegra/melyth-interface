use glam::{Vec2, Vec3};
use melyth_action_values::grease_pencil::brush::EraserMode;
use melyth_action_values::grease_pencil::brush::GreasePencilBrushSettings;
use melyth_action_values::grease_pencil::paint_tool::DrawingPlane;
use melyth_action_values::grease_pencil::paint_tool::GreasePencilPaintToolSettings;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_grease_pencil::painting::stroke_smoothing::BlurShape;
use melyth_grease_pencil::painting::stroke_smoothing::gaussian_blur_1d;
use melyth_grease_pencil::painting::stroke_smoothing::simplified_points;
use melyth_grease_pencil_core::grease_pencil_brush_settings::GreasePencilBrushSettingsRules;
use melyth_json_edge::embedded_data::{decoded_document, encoded_document_line};

const TOLERANCE: f32 = 1e-5;

#[test]
fn blurring_a_straight_line_keeps_it_straight_and_its_ends_fixed() {
    let line: Vec<Vec3> = (0..10).map(|index| Vec3::new(index as f32, 0.0, 0.0)).collect();
    let shape = BlurShape { iterations: 4, smooth_ends: false, keep_shape: true, cyclic: false };

    let blurred = gaussian_blur_1d(&line, shape, &[1.0; 10]);

    assert!(blurred[0].distance(line[0]) < TOLERANCE);
    assert!(blurred[9].distance(line[9]) < TOLERANCE);
    assert!(blurred.iter().all(|point| point.y.abs() < TOLERANCE && point.z.abs() < TOLERANCE));
}

#[test]
fn blurring_pulls_a_spike_towards_its_neighbours() {
    let mut zigzag: Vec<f32> = vec![0.0; 9];

    zigzag[4] = 1.0;

    let shape = BlurShape { iterations: 2, smooth_ends: true, keep_shape: false, cyclic: false };

    let blurred = gaussian_blur_1d(&zigzag, shape, &[1.0; 9]);

    assert!(blurred[4] < 1.0 && blurred[4] > 0.0);
    assert!(blurred[3] > 0.0);
}

#[test]
fn simplifying_drops_collinear_points_and_keeps_the_corner() {
    let points = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(5.0, 0.0),
        Vec2::new(10.0, 0.0),
        Vec2::new(10.0, 5.0),
        Vec2::new(10.0, 10.0),
    ];

    let removed = simplified_points(&points, false, 0.5);

    assert_eq!(removed, vec![false, true, false, true, false]);
}

#[test]
fn brush_and_tool_settings_read_back_what_was_written_and_round_trip_through_json() {
    let mut brush = GreasePencilBrushSettings::default();
    let mut tool = GreasePencilPaintToolSettings::default();

    assert!(brush.write("eraser_mode", &PropertyValue::Choice("HARD".to_owned())));
    assert!(brush.write("active_smooth_factor", &PropertyValue::Float(0.35)));
    assert!(brush.write("dilate", &PropertyValue::Int(-3)));
    assert!(tool.write("lock_axis", &PropertyValue::Choice("AXIS_Z".to_owned())));
    assert!(!brush.write("no_such_setting", &PropertyValue::Boolean(true)));

    assert_eq!(brush.eraser_mode, EraserMode::Hard);
    assert_eq!(brush.read("dilate"), Some(PropertyValue::Int(-3)));
    assert_eq!(tool.drawing_plane, DrawingPlane::AxisZ);

    let saved = encoded_document_line(&(brush.clone(), tool.clone())).expect("settings serialize");
    let loaded: (GreasePencilBrushSettings, GreasePencilPaintToolSettings) =
        decoded_document(&saved).expect("settings load");

    assert_eq!(loaded, (brush, tool));
}
