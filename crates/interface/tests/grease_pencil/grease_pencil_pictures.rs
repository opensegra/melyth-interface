use std::collections::BTreeMap;

use glam::{Mat4, Vec2, Vec3, Vec4};
use melyth_action_values::curves::geometry::CurvesGeometry;
use melyth_action_values::document::grease_pencil_id::GreasePencilId;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::grease_pencil::effect_stack::EffectStack;
use melyth_action_values::grease_pencil::material_style::GreasePencilMaterialStyle;
use melyth_action_values::grease_pencil::onion_skinning::OnionSkinningSettings;
use melyth_action_values::grease_pencil::stroke_attributes::StrokeCap;
use melyth_grease_pencil::data::grease_pencil::GreasePencil;
use melyth_grease_pencil::data::vertex_group_weights::NO_ACTIVE_WEIGHT;
use melyth_action_values::grease_pencil::grease_pencil_choices::FrameKeyType;
use melyth_grease_pencil_core::stroke_attributes::END_CAP;
use melyth_grease_pencil_core::stroke_attributes::FILL_ID;
use melyth_grease_pencil_core::stroke_attributes::OPACITY;
use melyth_grease_pencil_core::stroke_attributes::RADIUS;
use melyth_grease_pencil_core::stroke_attributes::SELECTION;
use melyth_grease_pencil_core::stroke_attributes::START_CAP;
use melyth_grease_pencil_core::stroke_attributes::VERTEX_COLOR;
use melyth_grease_pencil_core::stroke_attributes::new_strokes;
use melyth_grease_pencil_core::stroke_attributes::set_colors;
use melyth_grease_pencil_core::stroke_attributes::set_flags;
use melyth_grease_pencil_core::stroke_attributes::set_floats;
use melyth_grease_pencil_core::stroke_attributes::set_int8s;
use melyth_grease_pencil_core::stroke_attributes::set_ints;
use melyth_grease_pencil_core::stroke_attributes::set_positions;
use melyth_operators::drawing::drawn_grease_pencil::CanvasGridSettings;
use melyth_operators::drawing::drawn_grease_pencil::DrawnGreasePencilObject;
use melyth_operators::drawing::drawn_grease_pencil::GreasePencilDrawView;
use melyth_operators::drawing::drawn_grease_pencil::StrokeDrawingMode;
use melyth_operators::drawing::drawn_grease_pencil::StrokeOverlaySettings;
use melyth_operators::drawing::grease_pencil_drawing::draw_grease_pencil_objects;
use melyth_operators::drawing::stroke_screen_points::thickness_pixels_of_radius;

const SIZE_PIXELS: u32 = 64;
const COLOR_TOLERANCE: f32 = 0.01;
const WIDTH_TOLERANCE_PIXELS: f32 = 1.0;
const ORTHO_HALF_EXTENT: f32 = 1.0;
const STROKE_DISTANCE: f32 = 1.0;

fn ortho_projection() -> Mat4 {
    glam::camera::rh::proj::directx::orthographic(
        -ORTHO_HALF_EXTENT,
        ORTHO_HALF_EXTENT,
        -ORTHO_HALF_EXTENT,
        ORTHO_HALF_EXTENT,
        0.1,
        10.0,
    )
}

fn drawn_view<'depth>(
    object_matrices: &'depth BTreeMap<PartId, Mat4>,
    frame: i32,
    is_viewport: bool,
) -> GreasePencilDrawView<'depth> {
    GreasePencilDrawView {
        world_to_clip: ortho_projection(),
        world_to_view: Mat4::IDENTITY,
        projection: ortho_projection(),
        width_pixels: SIZE_PIXELS,
        height_pixels: SIZE_PIXELS,
        frame,
        view_distances: None,
        object_matrices,
        is_viewport,
        simplify_fills: false,
        simplify_effects: false,
    }
}

fn straight_pixel(pixels: &[f32], column: usize, row: usize) -> Vec4 {
    let index = (row * SIZE_PIXELS as usize + column) * 4;
    let premultiplied = Vec4::new(pixels[index], pixels[index + 1], pixels[index + 2], pixels[index + 3]);

    if premultiplied.w <= 0.0 {
        return premultiplied;
    }

    (premultiplied.truncate() / premultiplied.w).extend(premultiplied.w)
}

fn line_strokes(points: &[Vec3], radius_metres: f32) -> CurvesGeometry {
    let mut strokes = new_strokes(&[points.len()]);

    set_positions(&mut strokes, points);
    set_floats(&mut strokes, RADIUS, vec![radius_metres; points.len()]);
    set_floats(&mut strokes, OPACITY, vec![1.0; points.len()]);

    strokes
}

fn grease_pencil_with(strokes: CurvesGeometry, frame: i32) -> GreasePencil {
    let mut grease_pencil = GreasePencil::new(GreasePencilId(1), "Strokes");
    let layer = grease_pencil.add_layer(None, "Layer");
    let Some(index) = grease_pencil.insert_frame(&layer, frame, 0, FrameKeyType::Keyframe) else {
        panic!("the layer takes a keyframe");
    };
    let Some(drawing) = grease_pencil.drawing_mut(index) else { panic!("the frame holds a drawing") };

    drawing.replace_strokes(strokes);

    grease_pencil
}

fn black_line_style() -> GreasePencilMaterialStyle {
    GreasePencilMaterialStyle { color: [0.0, 0.0, 0.0, 1.0], ..GreasePencilMaterialStyle::default() }
}

struct DrawnPicture {
    pixels: Vec<f32>,
}

fn drawn_picture(
    grease_pencil: &GreasePencil,
    style: GreasePencilMaterialStyle,
    overlay: StrokeOverlaySettings,
    (frame, onion): (i32, Option<&OnionSkinningSettings>),
) -> DrawnPicture {
    let matrices = BTreeMap::new();
    let effects = EffectStack::default();
    let view = drawn_view(&matrices, frame, true);
    let mut pixels = vec![0.0; (SIZE_PIXELS * SIZE_PIXELS * 4) as usize];
    let objects = vec![DrawnGreasePencilObject {
        part: PartId(1),
        grease_pencil,
        object_to_world: Mat4::IDENTITY,
        materials: vec![Some(style)],
        shader_effects: &effects,
        onion_skinning: onion,
        overlay,
        is_active: true,
    }];

    draw_grease_pencil_objects(&objects, &view, &mut pixels);

    DrawnPicture { pixels }
}

impl DrawnPicture {
    fn covered_rows_in_column(&self, column: usize) -> usize {
        (0..SIZE_PIXELS as usize).filter(|row| straight_pixel(&self.pixels, column, *row).w > 0.5).count()
    }

    fn covered_columns_in_row(&self, row: usize) -> usize {
        (0..SIZE_PIXELS as usize).filter(|column| straight_pixel(&self.pixels, *column, row).w > 0.5).count()
    }
}

#[test]
fn a_stroke_is_drawn_with_the_thickness_the_reference_derives_from_its_radius() {
    let radius_metres = 0.1;
    let strokes =
        line_strokes(&[Vec3::new(-0.5, 0.0, -STROKE_DISTANCE), Vec3::new(0.5, 0.0, -STROKE_DISTANCE)], radius_metres);
    let picture =
        drawn_picture(&grease_pencil_with(strokes, 1), black_line_style(), StrokeOverlaySettings::default(), (1, None));
    let centre = straight_pixel(&picture.pixels, 32, 32);
    let outside = straight_pixel(&picture.pixels, 2, 2);
    let expected_thickness =
        thickness_pixels_of_radius(radius_metres, Mat4::IDENTITY, &drawn_view(&BTreeMap::new(), 1, true), 1.0);

    assert!((centre.w - 1.0).abs() < COLOR_TOLERANCE, "the stroke covers its centre line: {centre:?}");
    assert!(centre.x < COLOR_TOLERANCE, "the stroke takes the material's black: {centre:?}");
    assert_eq!(outside.w, 0.0, "nothing is drawn away from the stroke");
    assert!(
        ((picture.covered_rows_in_column(32) as f32) - expected_thickness).abs() <= WIDTH_TOLERANCE_PIXELS,
        "the drawn thickness is radius * object scale * projection * viewport height: {} against {expected_thickness}",
        picture.covered_rows_in_column(32)
    );
}

#[test]
fn a_flat_cap_stops_at_the_last_point_and_a_round_cap_reaches_past_it() {
    let radius_metres = 0.2;
    let points = [Vec3::new(-0.5, 0.0, -STROKE_DISTANCE), Vec3::new(0.0, 0.0, -STROKE_DISTANCE)];
    let mut flat = line_strokes(&points, radius_metres);

    set_int8s(&mut flat, START_CAP, vec![StrokeCap::Flat.code()]);
    set_int8s(&mut flat, END_CAP, vec![StrokeCap::Flat.code()]);

    let round = line_strokes(&points, radius_metres);
    let flat_picture =
        drawn_picture(&grease_pencil_with(flat, 1), black_line_style(), StrokeOverlaySettings::default(), (1, None));
    let round_picture =
        drawn_picture(&grease_pencil_with(round, 1), black_line_style(), StrokeOverlaySettings::default(), (1, None));

    assert!(
        round_picture.covered_columns_in_row(32) > flat_picture.covered_columns_in_row(32),
        "the round caps extend the stroke by its radius at both ends: {} against {}",
        round_picture.covered_columns_in_row(32),
        flat_picture.covered_columns_in_row(32)
    );
    assert_eq!(straight_pixel(&flat_picture.pixels, 36, 32).w, 0.0, "a flat cap draws nothing past the last point");
    assert!(straight_pixel(&round_picture.pixels, 36, 32).w > 0.5, "a round cap draws past the last point");
}

#[test]
fn the_vertex_colour_and_the_layer_opacity_mix_into_the_stroke_colour() {
    let mut strokes =
        line_strokes(&[Vec3::new(-0.5, 0.0, -STROKE_DISTANCE), Vec3::new(0.5, 0.0, -STROKE_DISTANCE)], 0.1);

    set_colors(&mut strokes, VERTEX_COLOR, vec![Vec4::new(1.0, 0.0, 0.0, 1.0); 2]);

    let mut grease_pencil = grease_pencil_with(strokes, 1);

    if let Some(layer) = grease_pencil.layer_mut("Layer") {
        layer.opacity = 0.5;
    }

    let picture = drawn_picture(&grease_pencil, black_line_style(), StrokeOverlaySettings::default(), (1, None));
    let centre = straight_pixel(&picture.pixels, 32, 32);

    assert!(
        (centre.x - 1.0).abs() < COLOR_TOLERANCE,
        "a fully opaque vertex colour replaces the material's: {centre:?}"
    );
    assert!((centre.w - 0.5).abs() < COLOR_TOLERANCE, "the layer's opacity scales the drawn alpha: {centre:?}");
}

#[test]
fn a_fill_covers_the_inside_of_its_closed_stroke() {
    let mut strokes = new_strokes(&[4]);

    set_positions(
        &mut strokes,
        &[
            Vec3::new(-0.5, -0.5, -STROKE_DISTANCE),
            Vec3::new(0.5, -0.5, -STROKE_DISTANCE),
            Vec3::new(0.5, 0.5, -STROKE_DISTANCE),
            Vec3::new(-0.5, 0.5, -STROKE_DISTANCE),
        ],
    );
    set_floats(&mut strokes, RADIUS, vec![0.01; 4]);
    set_floats(&mut strokes, OPACITY, vec![1.0; 4]);
    set_ints(&mut strokes, FILL_ID, vec![1]);

    let style = GreasePencilMaterialStyle {
        color: [0.0, 0.0, 0.0, 1.0],
        fill_color: [0.0, 1.0, 0.0, 1.0],
        ..GreasePencilMaterialStyle::default()
    };
    let picture = drawn_picture(&grease_pencil_with(strokes, 1), style, StrokeOverlaySettings::default(), (1, None));
    let inside = straight_pixel(&picture.pixels, 32, 32);

    assert!((inside.y - 1.0).abs() < COLOR_TOLERANCE, "the fill takes the material's fill colour: {inside:?}");
    assert!((inside.w - 1.0).abs() < COLOR_TOLERANCE, "the fill is opaque inside the stroke: {inside:?}");
    assert_eq!(straight_pixel(&picture.pixels, 2, 32).w, 0.0, "the fill stops at the stroke");
}

fn ghosted_grease_pencil() -> GreasePencil {
    let mut grease_pencil = GreasePencil::new(GreasePencilId(2), "Ghosts");
    let layer = grease_pencil.add_layer(None, "Layer");

    for (frame, height) in [(1, 0.5), (2, 0.0), (3, -0.5)] {
        let Some(index) = grease_pencil.insert_frame(&layer, frame, 0, FrameKeyType::Keyframe) else {
            panic!("every frame takes a keyframe");
        };

        let strokes =
            line_strokes(&[Vec3::new(-0.5, height, -STROKE_DISTANCE), Vec3::new(0.5, height, -STROKE_DISTANCE)], 0.1);
        let Some(drawing) = grease_pencil.drawing_mut(index) else { panic!("the frame holds a drawing") };

        drawing.replace_strokes(strokes);
    }

    grease_pencil
}

#[test]
fn onion_skin_ghosts_draw_the_frames_before_and_after_in_their_tints() {
    let settings = OnionSkinningSettings {
        use_custom_colors: true,
        color_before: Vec3::new(1.0, 0.0, 0.0),
        color_after: Vec3::new(0.0, 0.0, 1.0),
        opacity: 1.0,
        use_fade: false,
        ..OnionSkinningSettings::default()
    };
    let picture = drawn_picture(
        &ghosted_grease_pencil(),
        black_line_style(),
        StrokeOverlaySettings::default(),
        (2, Some(&settings)),
    );
    let before = straight_pixel(&picture.pixels, 32, 16);
    let current = straight_pixel(&picture.pixels, 32, 32);
    let after = straight_pixel(&picture.pixels, 32, 48);

    assert!((before.x - 1.0).abs() < COLOR_TOLERANCE, "the earlier frame takes the Before tint: {before:?}");
    assert!((after.z - 1.0).abs() < COLOR_TOLERANCE, "the later frame takes the After tint: {after:?}");
    assert!(current.x < COLOR_TOLERANCE && current.w > 0.5, "the current frame keeps its own colour: {current:?}");
}

#[test]
fn no_ghost_is_drawn_for_a_frame_that_does_not_exist() {
    let settings = OnionSkinningSettings { frames_before: 3, frames_after: 3, ..OnionSkinningSettings::default() };
    let mut grease_pencil = GreasePencil::new(GreasePencilId(3), "OneFrame");
    let layer = grease_pencil.add_layer(None, "Layer");
    let Some(index) = grease_pencil.insert_frame(&layer, 2, 0, FrameKeyType::Keyframe) else {
        panic!("the layer takes a keyframe");
    };
    let Some(drawing) = grease_pencil.drawing_mut(index) else { panic!("the frame holds a drawing") };

    drawing.replace_strokes(line_strokes(
        &[Vec3::new(-0.5, 0.0, -STROKE_DISTANCE), Vec3::new(0.5, 0.0, -STROKE_DISTANCE)],
        0.1,
    ));

    let ghosted =
        drawn_picture(&grease_pencil, black_line_style(), StrokeOverlaySettings::default(), (2, Some(&settings)));
    let plain = drawn_picture(&grease_pencil, black_line_style(), StrokeOverlaySettings::default(), (2, None));
    let drawn_pixels = |picture: &DrawnPicture| picture.pixels.chunks(4).filter(|pixel| pixel[3] > 0.0).count();

    assert!(straight_pixel(&ghosted.pixels, 32, 32).w > 0.5, "the held frame is drawn");
    assert_eq!(
        drawn_pixels(&ghosted),
        drawn_pixels(&plain),
        "a frame that does not exist leaves no ghost: ghosts come only from the layer's own keyframes"
    );
}

#[test]
fn the_edit_overlay_draws_points_in_the_selection_colour() {
    let mut strokes =
        line_strokes(&[Vec3::new(-0.5, 0.0, -STROKE_DISTANCE), Vec3::new(0.5, 0.0, -STROKE_DISTANCE)], 0.01);

    set_flags(&mut strokes, SELECTION, vec![true, false]);

    let overlay = StrokeOverlaySettings { mode: StrokeDrawingMode::Edit, ..StrokeOverlaySettings::default() };
    let picture = drawn_picture(&grease_pencil_with(strokes, 1), black_line_style(), overlay, (1, None));
    let selected = straight_pixel(&picture.pixels, 16, 32);
    let unselected = straight_pixel(&picture.pixels, 48, 32);

    assert!(
        (selected.x - 1.0).abs() < COLOR_TOLERANCE && selected.y > 0.4 && selected.y < 0.6,
        "a selected point is drawn in the theme's Grease Pencil vertex select colour: {selected:?}"
    );
    assert!(
        unselected.x < COLOR_TOLERANCE && unselected.w > 0.5,
        "an unselected point is drawn in the theme's Grease Pencil vertex colour: {unselected:?}"
    );
}

#[test]
fn the_canvas_grid_draws_its_lines_when_the_overlay_asks_for_them() {
    let strokes = line_strokes(&[Vec3::new(-0.1, 0.0, -STROKE_DISTANCE), Vec3::new(0.1, 0.0, -STROKE_DISTANCE)], 0.01);
    let overlay = StrokeOverlaySettings {
        mode: StrokeDrawingMode::Paint,
        canvas_grid: Some(CanvasGridSettings {
            subdivisions: 2,
            scale: Vec2::splat(0.5),
            ..CanvasGridSettings::default()
        }),
        ..StrokeOverlaySettings::default()
    };
    let grease_pencil = grease_pencil_with(strokes, 1);
    let with_grid = drawn_picture(&grease_pencil, black_line_style(), overlay, (1, None));
    let without_grid = drawn_picture(&grease_pencil, black_line_style(), StrokeOverlaySettings::default(), (1, None));
    let drawn_pixels = |picture: &DrawnPicture| picture.pixels.chunks(4).filter(|pixel| pixel[3] > 0.1).count();

    assert!(
        drawn_pixels(&with_grid) > drawn_pixels(&without_grid) + 50,
        "the canvas grid adds its five by five lines: {} against {}",
        drawn_pixels(&with_grid),
        drawn_pixels(&without_grid)
    );
}

#[test]
fn the_weight_paint_overlay_colours_points_by_the_active_vertex_group() {
    let strokes = line_strokes(&[Vec3::new(-0.5, 0.0, -STROKE_DISTANCE), Vec3::new(0.5, 0.0, -STROKE_DISTANCE)], 0.01);
    let mut grease_pencil = grease_pencil_with(strokes, 1);

    grease_pencil.vertex_group_names = vec!["Group".to_owned()];
    grease_pencil.active_vertex_group = Some(0);

    let Some(drawing) = grease_pencil.drawing_mut(0) else { panic!("the frame holds a drawing") };

    drawing.vertex_group_names = vec!["Group".to_owned()];
    drawing.set_weights("Group", &[0.0, 1.0]);

    let overlay = StrokeOverlaySettings { mode: StrokeDrawingMode::WeightPaint, ..StrokeOverlaySettings::default() };
    let picture = drawn_picture(&grease_pencil, black_line_style(), overlay, (1, None));
    let no_weight = straight_pixel(&picture.pixels, 16, 32);
    let full_weight = straight_pixel(&picture.pixels, 48, 32);

    assert!(no_weight.z > 0.1 && no_weight.x < COLOR_TOLERANCE, "weight zero takes the ramp's blue end: {no_weight:?}");
    assert!(
        (full_weight.x - 1.0).abs() < COLOR_TOLERANCE && full_weight.y < COLOR_TOLERANCE,
        "weight one takes the ramp's red end: {full_weight:?}"
    );
}

#[test]
fn a_point_outside_the_active_group_and_a_weight_out_of_range_take_their_own_colours() {
    use melyth_operators::drawing::weight_overlay_colours::weight_overlay_color;

    let no_weight = weight_overlay_color(NO_ACTIVE_WEIGHT);
    let out_of_range = weight_overlay_color(1.5);
    let half = weight_overlay_color(0.5);

    assert_eq!(no_weight.to_array(), [0.0, 0.0, 0.0, 1.0], "no weight in the group draws the wire colour");
    assert_eq!(out_of_range.to_array(), [1.0, 0.0, 1.0, 1.0], "a weight outside 0..1 draws the error magenta");
    assert!(half.y > 0.4 && half.x < 0.05 && half.z < 0.05, "the middle of the ramp is green: {half:?}");
}
