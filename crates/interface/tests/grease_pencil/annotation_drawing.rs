use glam::{Mat4, Vec3};
use melyth_action_values::document::grease_pencil_id::GreasePencilId;
use melyth_grease_pencil::data::grease_pencil::GreasePencil;
use melyth_action_values::grease_pencil::annotation::AnnotationSpace;
use melyth_action_values::grease_pencil::grease_pencil_choices::FrameKeyType;
use melyth_grease_pencil_core::stroke_attributes::{ANNOTATION_SPACE, new_strokes, set_int8s, set_positions};
use melyth_operators::drawing::annotation_drawing::AnnotationView;
use melyth_operators::drawing::annotation_drawing::draw_annotations;

const WIDTH: u32 = 20;
const HEIGHT: u32 = 10;
const BACKGROUND: [f32; 4] = [0.1, 0.1, 0.1, 1.0];

fn annotation_with_stroke(points: &[Vec3], space: AnnotationSpace) -> (GreasePencil, String) {
    let mut annotation = GreasePencil::new_annotation(GreasePencilId(1), "Annotations");
    let layer = annotation.add_layer(None, "");
    let index = annotation
        .insert_frame(&layer, 1, 0, FrameKeyType::Keyframe)
        .unwrap_or_else(|| panic!("a keyframe on frame 1"));
    let mut stroke = new_strokes(&[points.len()]);

    set_positions(&mut stroke, points);
    set_int8s(&mut stroke, ANNOTATION_SPACE, vec![space.code()]);

    *annotation.drawing_mut(index).unwrap_or_else(|| panic!("the keyframe's drawing")).strokes_mut() = stroke;

    (annotation, layer)
}

fn drawn(annotation: &GreasePencil, distances: Option<&[f32]>) -> Vec<f32> {
    let view = AnnotationView {
        world_to_clip: Mat4::IDENTITY,
        world_to_view: Mat4::IDENTITY,
        width_pixels: WIDTH,
        height_pixels: HEIGHT,
        view_distances: distances,
    };
    let mut pixels = BACKGROUND.repeat((WIDTH * HEIGHT) as usize);

    draw_annotations(annotation, 1, &view, &mut pixels);

    pixels
}

fn pixel(pixels: &[f32], column: u32, row: u32) -> [f32; 4] {
    let start = 4 * (row * WIDTH + column) as usize;

    [pixels[start], pixels[start + 1], pixels[start + 2], pixels[start + 3]]
}

fn assert_close(actual: [f32; 4], expected: [f32; 4], what: &str) {
    for (channel, (got, wanted)) in actual.iter().zip(expected).enumerate() {
        assert!((got - wanted).abs() < 1e-6, "{what}: channel {channel} is {got}, expected {wanted}");
    }
}

#[test]
fn a_view_space_note_is_drawn_in_percent_of_the_frame_from_the_bottom_in_its_layer_colour() {
    let (annotation, _) =
        annotation_with_stroke(&[Vec3::new(25.0, 50.0, 0.0), Vec3::new(75.0, 50.0, 0.0)], AnnotationSpace::View);
    let pixels = drawn(&annotation, None);

    assert_close(pixel(&pixels, 10, 5), [0.38, 0.61, 0.78, 1.0], "the middle of the three pixel line");
    assert_close(pixel(&pixels, 10, 4), [0.38, 0.61, 0.78, 1.0], "the row above the line's centre");
    assert_close(pixel(&pixels, 10, 0), BACKGROUND, "the top row");
    assert_close(pixel(&pixels, 0, 5), BACKGROUND, "left of the line's start");
}

#[test]
fn a_hidden_layer_and_a_frame_before_the_first_key_draw_nothing() {
    let (mut annotation, layer) =
        annotation_with_stroke(&[Vec3::new(25.0, 50.0, 0.0), Vec3::new(75.0, 50.0, 0.0)], AnnotationSpace::View);
    let view = AnnotationView {
        world_to_clip: Mat4::IDENTITY,
        world_to_view: Mat4::IDENTITY,
        width_pixels: WIDTH,
        height_pixels: HEIGHT,
        view_distances: None,
    };
    let mut before_first_key = BACKGROUND.repeat((WIDTH * HEIGHT) as usize);

    draw_annotations(&annotation, 0, &view, &mut before_first_key);
    assert!(before_first_key.chunks(4).all(|texel| texel == BACKGROUND));

    if let Some(found) = annotation.layer_mut(&layer) {
        found.node.hidden = true;
    }

    assert!(drawn(&annotation, None).chunks(4).all(|texel| texel == BACKGROUND));
}

#[test]
fn a_world_space_note_behind_the_scene_shows_only_when_drawn_in_front() {
    let (mut annotation, layer) =
        annotation_with_stroke(&[Vec3::new(-0.8, 0.0, -2.0), Vec3::new(0.8, 0.0, -2.0)], AnnotationSpace::World);
    let scene_distances = vec![1.0; (WIDTH * HEIGHT) as usize];

    assert_close(
        pixel(&drawn(&annotation, Some(&scene_distances)), 10, 5),
        [0.38, 0.61, 0.78, 1.0],
        "In Front ignores the scene's depth",
    );

    if let Some(style) = annotation.layer_mut(&layer).and_then(|found| found.annotation.as_mut()) {
        style.show_in_front = false;
    }

    assert_close(
        pixel(&drawn(&annotation, Some(&scene_distances)), 10, 5),
        BACKGROUND,
        "two metres away is behind a surface one metre away",
    );
    assert_close(
        pixel(&drawn(&annotation, None), 10, 5),
        [0.38, 0.61, 0.78, 1.0],
        "without a depth pass nothing hides the note",
    );
}
