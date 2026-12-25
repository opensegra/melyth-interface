use std::collections::{BTreeMap, BTreeSet};

use glam::{Mat4, Vec2, Vec3};
use melyth_action_values::curves::geometry::CurvesGeometry;
use melyth_action_values::document::grease_pencil_id::GreasePencilId;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::grease_pencil::stroke_style::TextureSettings;
use melyth_action_values::rigging::lineart::LineartSettings;
use melyth_action_values::rigging::lineart::LineartSource;
use melyth_foundation::mesh::{AttributeDomain, AttributeValues};
use melyth_grease_pencil::data::grease_pencil::GreasePencil;
use melyth_action_values::grease_pencil::grease_pencil_choices::FrameKeyType;
use melyth_grease_pencil_core::stroke_attributes::{
    FILL_ID, RADIUS, floats_or_default, ints_or_default, set_ints, set_positions,
};
use melyth_nodes::grease_pencil_modifiers::lineart_cache::LineartRun;
use melyth_nodes::grease_pencil_modifiers::lineart_cache::generate_line_art_stack;
use melyth_nodes::grease_pencil_modifiers::lineart_chaining::ChainPoint;
use melyth_nodes::grease_pencil_modifiers::lineart_chaining::LineChain;
use melyth_nodes::grease_pencil_modifiers::lineart_edges::EDGE_CONTOUR;
use melyth_nodes::grease_pencil_modifiers::lineart_edges::EDGE_CREASE;
use melyth_nodes::grease_pencil_modifiers::lineart_edges::EDGE_PROJECTED_SHADOW;
use melyth_nodes::grease_pencil_modifiers::lineart_edges::enabled_edge_kinds;
use melyth_nodes::grease_pencil_modifiers::lineart_edges::feature_edges;
use melyth_nodes::grease_pencil_modifiers::lineart_edges::triangle_grid;
use melyth_nodes::grease_pencil_modifiers::lineart_occlusion::OcclusionSettings;
use melyth_nodes::grease_pencil_modifiers::lineart_occlusion::occluded_segments;
use melyth_nodes::grease_pencil_modifiers::lineart_scene::LineartCamera;
use melyth_nodes::grease_pencil_modifiers::lineart_scene::LineartLight;
use melyth_nodes::grease_pencil_modifiers::lineart_scene::LineartMesh;
use melyth_nodes::grease_pencil_modifiers::lineart_scene::LineartScene;
use melyth_nodes::grease_pencil_modifiers::lineart_scene::projected_scene;
use melyth_nodes::grease_pencil_modifiers::lineart_shadow::shadow_stage;
use melyth_nodes::grease_pencil_modifiers::lineart_strokes::LineartComputation;
use melyth_nodes::grease_pencil_modifiers::lineart_strokes::LineartEvaluation;
use melyth_nodes::grease_pencil_modifiers::lineart_strokes::chains_as_strokes;
use melyth_nodes::grease_pencil_modifiers::lineart_strokes::computed_line_art;
use melyth_nodes::grease_pencil_modifiers::lineart_strokes::next_free_fill_id;
use melyth_nodes::grease_pencil_modifiers::texture_fill_transform::FillTransform;
use melyth_nodes::grease_pencil_modifiers::texture_fill_transform::fill_transform_of;
use melyth_nodes::grease_pencil_modifiers::texture_fill_transform::layer_to_texture_rows;
use melyth_nodes::grease_pencil_modifiers::texture_fill_transform::write_fill_transforms;

const LENGTH_TOLERANCE: f32 = 1e-3;
const TRANSFORM_TOLERANCE: f32 = 1e-4;

fn corner(index: u32) -> Vec3 {
    let sign = |bit: u32| if index & bit != 0 { 1.0 } else { -1.0 };

    Vec3::new(sign(1), sign(2), sign(4))
}

fn cube() -> LineartMesh {
    let triangles = vec![
        [1, 3, 5],
        [3, 7, 5],
        [2, 6, 3],
        [6, 7, 3],
        [4, 5, 6],
        [5, 7, 6],
        [0, 4, 6],
        [0, 6, 2],
        [0, 1, 5],
        [0, 5, 4],
        [0, 2, 3],
        [0, 3, 1],
    ];
    let mut mesh = LineartMesh::new(PartId(1), (0..8).map(corner).collect(), triangles);

    mesh.triangle_faces = (0..12).map(|triangle| triangle / 2).collect();

    mesh
}

fn orthographic_camera(eye: Vec3, up: Vec3) -> LineartCamera {
    LineartCamera {
        camera_to_world: glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, up).inverse(),
        projection: glam::camera::rh::proj::opengl::orthographic(-4.0, 4.0, -4.0, 4.0, 0.1, 100.0),
        is_perspective: false,
    }
}

fn cube_scene() -> LineartScene {
    LineartScene {
        meshes: vec![cube()],
        camera: Some(orthographic_camera(Vec3::splat(5.0), Vec3::Z)),
        active_camera_world_point: None,
        light: None,
    }
}

fn sorted_pair(ids: [usize; 2]) -> (usize, usize) {
    (ids[0].min(ids[1]), ids[0].max(ids[1]))
}

#[test]
fn cube_seen_from_its_corner_shows_six_contours_and_three_creases_and_hides_the_far_corner() {
    let scene = cube_scene();
    let settings = LineartSettings::default();
    let camera = scene.camera.unwrap_or_else(|| panic!("no camera"));
    let view = projected_scene(&scene, &camera, settings.overscan);
    let grid = triangle_grid(&view);
    let edges = feature_edges(&scene, &view, &settings, enabled_edge_kinds(&settings));
    let segments = occluded_segments(
        &edges,
        &view,
        &grid,
        &OcclusionSettings { use_back_face_culling: false, allow_overlap: false },
    );
    let mut visible_length: BTreeMap<(usize, usize), f32> = BTreeMap::new();
    let mut kinds: BTreeMap<(usize, usize), u16> = BTreeMap::new();

    for edge in &edges {
        let ids = edge.vertex_ids.unwrap_or_else(|| panic!("a cube edge has vertices"));

        kinds.insert(sorted_pair(ids), edge.kind);
    }

    for segment in segments.iter().filter(|segment| segment.occlusion == 0) {
        let ids = edges[segment.edge].vertex_ids.unwrap_or_else(|| panic!("a cube edge has vertices"));

        *visible_length.entry(sorted_pair(ids)).or_default() += segment.end_parameter - segment.start_parameter;
    }

    let contours: BTreeSet<(usize, usize)> = [(2, 3), (4, 5), (1, 3), (4, 6), (1, 5), (2, 6)].into();
    let near_creases: BTreeSet<(usize, usize)> = [(6, 7), (5, 7), (3, 7)].into();
    let far_creases: BTreeSet<(usize, usize)> = [(0, 1), (0, 2), (0, 4)].into();
    let expected_shown: BTreeSet<(usize, usize)> = contours.union(&near_creases).copied().collect();
    let shown: BTreeSet<(usize, usize)> =
        visible_length.iter().filter(|(_, length)| **length > LENGTH_TOLERANCE).map(|(pair, _)| *pair).collect();

    assert_eq!(kinds.len(), 12);
    assert!(contours.iter().all(|pair| kinds[pair] & EDGE_CONTOUR != 0));
    assert!(near_creases.iter().chain(&far_creases).all(|pair| kinds[pair] == EDGE_CREASE));
    assert_eq!(shown, expected_shown);
    assert!(shown.iter().all(|pair| (visible_length[pair] - 1.0).abs() < LENGTH_TOLERANCE));
    assert!(far_creases.is_disjoint(&shown));

    let cache = computed_line_art(&scene, &settings, &LineartComputation::of(&settings))
        .unwrap_or_else(|error| panic!("{error}"));
    let contour_chains: Vec<usize> =
        cache.chains.iter().filter(|chain| chain.kind == EDGE_CONTOUR).map(|chain| chain.points.len()).collect();
    let crease_spans: usize =
        cache.chains.iter().filter(|chain| chain.kind == EDGE_CREASE).map(|chain| chain.points.len() - 1).sum();

    assert_eq!(contour_chains, vec![7]);
    assert_eq!(crease_spans, 3);
}

fn square(part: u64, half_size: f32, height: f32) -> LineartMesh {
    let positions = vec![
        Vec3::new(-half_size, -half_size, height),
        Vec3::new(half_size, -half_size, height),
        Vec3::new(half_size, half_size, height),
        Vec3::new(-half_size, half_size, height),
    ];

    LineartMesh::new(PartId(part), positions, vec![[0, 1, 2], [0, 2, 3]])
}

fn plate_over_ground() -> LineartScene {
    LineartScene {
        meshes: vec![square(1, 0.5, 1.0), square(2, 3.0, 0.0)],
        active_camera_world_point: None,
        camera: Some(LineartCamera {
            camera_to_world: Mat4::from_translation(Vec3::new(0.0, 0.0, 10.0)),
            projection: glam::camera::rh::proj::opengl::orthographic(-4.0, 4.0, -4.0, 4.0, 0.1, 100.0),
            is_perspective: false,
        }),
        light: Some(LineartLight {
            light_to_world: Mat4::from_translation(Vec3::new(0.0, 0.0, 10.0))
                * Mat4::from_rotation_x(60.0f32.to_radians()),
            is_sun: true,
        }),
    }
}

#[test]
fn a_sun_at_sixty_degrees_casts_the_plate_outline_onto_the_ground_shifted_by_tan_sixty() {
    let scene = plate_over_ground();
    let settings = LineartSettings { use_shadow: true, ..LineartSettings::default() };
    let camera = scene.camera.unwrap_or_else(|| panic!("no camera"));
    let light = scene.light.unwrap_or_else(|| panic!("no light"));
    let view = projected_scene(&scene, &camera, settings.overscan);
    let stage = shadow_stage(&scene, &settings, &light, &view);
    let shift = 60.0f32.to_radians().tan();
    let on_outline = |point: Vec3| {
        let inside_x = point.x.abs() <= 0.5 + LENGTH_TOLERANCE;
        let inside_y = point.y >= -0.5 + shift - LENGTH_TOLERANCE && point.y <= 0.5 + shift + LENGTH_TOLERANCE;
        let on_side = (point.x.abs() - 0.5).abs() < LENGTH_TOLERANCE
            || (point.y - (-0.5 + shift)).abs() < LENGTH_TOLERANCE
            || (point.y - (0.5 + shift)).abs() < LENGTH_TOLERANCE;

        point.z.abs() < LENGTH_TOLERANCE && inside_x && inside_y && on_side
    };
    let total_length: f32 = stage.projected_shadows.iter().map(|edge| edge.start.world.distance(edge.end.world)).sum();

    assert!(!stage.projected_shadows.is_empty());
    assert!(stage.projected_shadows.iter().all(|edge| on_outline(edge.start.world) && on_outline(edge.end.world)));
    assert!((total_length - 4.0).abs() < LENGTH_TOLERANCE);

    let cache = computed_line_art(&scene, &settings, &LineartComputation::of(&settings))
        .unwrap_or_else(|error| panic!("{error}"));
    let shadow_length: f32 = cache
        .chains
        .iter()
        .filter(|chain| chain.kind == EDGE_PROJECTED_SHADOW && chain.occlusion == 0)
        .flat_map(|chain| chain.points.windows(2).map(|pair| pair[0].world.distance(pair[1].world)))
        .sum();

    assert!((shadow_length - 4.0).abs() < LENGTH_TOLERANCE);
}

fn line_art_run(settings: &LineartSettings) -> LineartRun<'_> {
    LineartRun {
        settings,
        is_enabled: true,
        evaluation: LineartEvaluation {
            frame: 1,
            object_to_world: Mat4::IDENTITY,
            target_material_slot: None,
            source_members: None,
        },
    }
}

#[test]
fn line_art_modifiers_that_use_the_cache_share_one_computation() {
    let scene = cube_scene();
    let shared = LineartSettings {
        source_type: LineartSource::Scene,
        target_layer: "Lines".to_owned(),
        use_cache: true,
        ..LineartSettings::default()
    };
    let own = LineartSettings { use_cache: false, ..shared.clone() };
    let mut grease_pencil = GreasePencil::new(GreasePencilId(1), "Line Art");

    grease_pencil.add_layer(None, "Lines");

    let cached = generate_line_art_stack(&mut grease_pencil, &[line_art_run(&shared), line_art_run(&shared)], &scene)
        .unwrap_or_else(|error| panic!("{error}"));
    let separate = generate_line_art_stack(&mut grease_pencil, &[line_art_run(&shared), line_art_run(&own)], &scene)
        .unwrap_or_else(|error| panic!("{error}"));
    let layer = grease_pencil.layer("Lines").unwrap_or_else(|| panic!("no layer"));
    let drawing = grease_pencil.drawing_at(layer, 1).unwrap_or_else(|| panic!("no drawing"));

    assert_eq!(cached, 1);
    assert_eq!(separate, 2);
    assert_eq!(drawing.strokes().curve_count() % 4, 0);
    assert!(drawing.strokes().curve_count() > 0);
}

fn square_stroke() -> CurvesGeometry {
    let mut strokes = CurvesGeometry::from_sizes(&[4]);

    set_positions(
        &mut strokes,
        &[Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 0.0), Vec3::new(0.0, 1.0, 0.0)],
    );

    strokes
}

fn curve_pair(strokes: &CurvesGeometry, name: &str) -> Vec2 {
    match strokes.attributes.get(name).map(|found| &found.values) {
        Some(AttributeValues::Float2(pairs)) => pairs[0],
        _ => panic!("{name} is missing"),
    }
}

#[test]
fn turning_a_fill_texture_a_quarter_moves_its_origin_to_two_zero() {
    let mut strokes = square_stroke();
    let settings = TextureSettings { fill_rotation: std::f32::consts::FRAC_PI_2, ..TextureSettings::default() };

    write_fill_transforms(&mut strokes, &settings, &[true]);

    let rotation = strokes.floats_or("uv_rotation", AttributeDomain::Curve, 0.0)[0];
    let translation = curve_pair(&strokes, "uv_translation");
    let scale = curve_pair(&strokes, "uv_scale");

    assert!((rotation - std::f32::consts::FRAC_PI_2).abs() < TRANSFORM_TOLERANCE);
    assert!(translation.distance(Vec2::new(2.0, 0.0)) < TRANSFORM_TOLERANCE);
    assert!(scale.distance(Vec2::ONE) < TRANSFORM_TOLERANCE);
}

#[test]
fn a_fill_transform_survives_the_texture_matrix_round_trip() {
    let strokes = square_stroke();
    let points = strokes.positions();
    let original =
        FillTransform { rotation_radians: 0.3, translation: Vec2::new(0.25, -0.5), scale: Vec2::new(2.0, 0.5) };
    let recovered = fill_transform_of(points, layer_to_texture_rows(points, &original));

    assert!((recovered.rotation_radians - original.rotation_radians).abs() < TRANSFORM_TOLERANCE);
    assert!(recovered.translation.distance(original.translation) < TRANSFORM_TOLERANCE);
    assert!(recovered.scale.distance(original.scale) < TRANSFORM_TOLERANCE);
}

fn quad(part: u64, corners: [Vec3; 4]) -> LineartMesh {
    LineartMesh::new(PartId(part), corners.to_vec(), vec![[0, 1, 2], [0, 2, 3]])
}

fn ground_through_the_camera() -> LineartScene {
    let ground = quad(
        2,
        [
            Vec3::new(-3.0, -1.0, 5.0),
            Vec3::new(3.0, -1.0, 5.0),
            Vec3::new(3.0, -1.0, -10.0),
            Vec3::new(-3.0, -1.0, -10.0),
        ],
    );
    let plate = quad(
        1,
        [Vec3::new(-0.5, 0.0, -3.0), Vec3::new(0.5, 0.0, -3.0), Vec3::new(0.5, 0.0, -4.0), Vec3::new(-0.5, 0.0, -4.0)],
    );

    LineartScene {
        meshes: vec![plate, ground],
        active_camera_world_point: None,
        camera: Some(LineartCamera {
            camera_to_world: Mat4::from_translation(Vec3::new(0.0, 1.0, 0.0)),
            projection: glam::camera::rh::proj::opengl::perspective(60.0f32.to_radians(), 1.0, 0.5, 100.0),
            is_perspective: true,
        }),
        light: Some(LineartLight {
            light_to_world: Mat4::from_translation(Vec3::new(0.0, 10.0, 0.0))
                * Mat4::from_rotation_x(-90.0f32.to_radians()),
            is_sun: true,
        }),
    }
}

#[test]
fn a_ground_crossing_the_near_plane_is_cut_along_the_line_at_half_a_metre() {
    let scene = ground_through_the_camera();
    let settings = LineartSettings { use_clip_plane_boundaries: true, ..LineartSettings::default() };
    let camera = scene.camera.unwrap_or_else(|| panic!("no camera"));
    let view = projected_scene(&scene, &camera, settings.overscan);
    let boundary_length: f32 = view
        .clip_boundaries
        .iter()
        .map(|boundary| {
            let [start, end] = boundary.vertices.map(|vertex| view.vertices[vertex].point.world);

            assert!((start.z + 0.5).abs() < LENGTH_TOLERANCE && (end.z + 0.5).abs() < LENGTH_TOLERANCE);
            assert!((start.y + 1.0).abs() < LENGTH_TOLERANCE && (end.y + 1.0).abs() < LENGTH_TOLERANCE);

            start.distance(end)
        })
        .sum();
    let kept_corners_in_front = view
        .triangles
        .iter()
        .filter(|triangle| !triangle.is_clipped)
        .flat_map(|triangle| triangle.vertices)
        .all(|vertex| view.vertices[vertex].point.clip.w >= 0.5 - LENGTH_TOLERANCE);
    let boundary_edges: f32 = feature_edges(&scene, &view, &settings, enabled_edge_kinds(&settings))
        .iter()
        .filter(|edge| edge.vertex_ids.is_none() && edge.kind == EDGE_CONTOUR)
        .map(|edge| edge.start.world.distance(edge.end.world))
        .sum();

    assert!((boundary_length - 6.0).abs() < LENGTH_TOLERANCE);
    assert!(kept_corners_in_front);
    assert!((boundary_edges - 6.0).abs() < LENGTH_TOLERANCE);
}

#[test]
fn a_ground_crossing_the_near_plane_still_receives_the_plate_shadow() {
    let scene = ground_through_the_camera();
    let settings = LineartSettings { use_shadow: true, ..LineartSettings::default() };
    let cache = computed_line_art(&scene, &settings, &LineartComputation::of(&settings))
        .unwrap_or_else(|error| panic!("{error}"));
    let shadow_length: f32 = cache
        .chains
        .iter()
        .filter(|chain| chain.kind == EDGE_PROJECTED_SHADOW && chain.occlusion == 0)
        .flat_map(|chain| chain.points.windows(2).map(|pair| pair[0].world.distance(pair[1].world)))
        .sum();

    assert!((shadow_length - 4.0).abs() < 0.01);
}

#[test]
fn line_art_fill_strokes_take_fill_ids_after_the_drawing_s_highest() {
    let scene = cube_scene();
    let settings = LineartSettings {
        source_type: LineartSource::Scene,
        target_layer: "Lines".to_owned(),
        fill_strokes: true,
        ..LineartSettings::default()
    };
    let mut existing = CurvesGeometry::from_sizes(&[2, 2]);

    set_ints(&mut existing, FILL_ID, vec![5, 2]);

    let mut grease_pencil = GreasePencil::new(GreasePencilId(1), "Line Art");

    grease_pencil.add_layer(None, "Lines");

    let drawing_index =
        grease_pencil.insert_frame("Lines", 1, 0, FrameKeyType::Keyframe).unwrap_or_else(|| panic!("no frame"));

    if let Some(drawing) = grease_pencil.drawing_mut(drawing_index) {
        *drawing.strokes_mut() = existing;
    }

    generate_line_art_stack(&mut grease_pencil, &[line_art_run(&settings)], &scene)
        .unwrap_or_else(|error| panic!("{error}"));

    let layer = grease_pencil.layer("Lines").unwrap_or_else(|| panic!("no layer"));
    let strokes = grease_pencil.drawing_at(layer, 1).unwrap_or_else(|| panic!("no drawing")).strokes();
    let fill_ids = ints_or_default(strokes, FILL_ID);
    let generated: Vec<i32> = fill_ids[2..].to_vec();

    assert_eq!(next_free_fill_id(&CurvesGeometry::from_sizes(&[3])), 1);
    assert_eq!(&fill_ids[..2], &[5, 2]);
    assert!(!generated.is_empty());
    assert_eq!(generated, (6..6 + generated.len() as i32).collect::<Vec<i32>>());
}

#[test]
fn line_art_strokes_take_half_the_radius_setting_as_the_reference_writes_them() {
    let point = |x: f32| ChainPoint { world: Vec3::new(x, 0.0, 0.0), screen: Vec2::new(x, 0.0), weight: 1.0 };
    let chain = LineChain {
        points: vec![point(0.0), point(1.0), point(2.0)],
        kind: EDGE_CONTOUR,
        occlusion: 0,
        material_mask: 0,
        intersection_mask: 0,
        mesh: 0,
        shadow_bits: 0,
        backdrop: None,
    };
    let settings = LineartSettings { radius: 0.01, ..LineartSettings::default() };
    let strokes = chains_as_strokes(&[&chain], Mat4::IDENTITY, &settings, None);
    let radii = floats_or_default(&strokes, RADIUS);

    assert_eq!(radii.len(), 3);
    assert!(radii.iter().all(|radius| (radius - 0.005).abs() < 1e-7));
}
