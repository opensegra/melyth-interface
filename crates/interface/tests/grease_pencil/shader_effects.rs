use melyth_geometry::curve_curves_core::curves_geometry::CurvesGeometryRules;
use melyth_grease_pencil_core::effect_stack::EffectStackRules;
use melyth_grease_pencil_core::shader_effect::ShaderEffectRules;
use std::collections::BTreeMap;

use glam::{Mat4, Vec2, Vec3, Vec4};
use melyth_action_values::curves::geometry::CurvesGeometry;
use melyth_action_values::grease_pencil::effect::ColorizeMode;
use melyth_action_values::grease_pencil::effect::ColorizeSettings;
use melyth_action_values::grease_pencil::effect::FlipSettings;
use melyth_action_values::grease_pencil::effect::GlowSettings;
use melyth_action_values::grease_pencil::effect_stack::EffectStack;
use melyth_action_values::grease_pencil::shader_effect::EffectKind;
use melyth_action_values::grease_pencil::shader_effect::EffectSettings;
use melyth_action_values::grease_pencil::shader_effect::ShaderEffect;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_foundation::mesh::{AttributeDomain, AttributeType, AttributeValues};
use melyth_grease_pencil::effects::effect_passes::PassBlend;
use melyth_grease_pencil::effects::effect_passes::PassShader;
use melyth_grease_pencil::effects::effect_passes::gaussian_weight;
use melyth_grease_pencil::effects::effect_rendering::effect_passes;
use melyth_grease_pencil::effects::effect_rendering::rendered_with_effects;
use melyth_grease_pencil::effects::effect_view::EffectView;
use melyth_grease_pencil::effects::fill_triangulation::triangulated_fills;
use melyth_grease_pencil::effects::layer_buffer::LayerBuffer;

const TOLERANCE: f32 = 1e-5;

fn camera_view() -> EffectView {
    EffectView {
        view_projection: glam::camera::rh::proj::directx::perspective(0.8, 1.0, 0.1, 100.0)
            * Mat4::from_translation(Vec3::new(0.0, 0.0, -5.0)),
        projection: glam::camera::rh::proj::directx::perspective(0.8, 1.0, 0.1, 100.0),
        viewport_size_pixels: Vec2::new(16.0, 16.0),
        object_to_world: Mat4::IDENTITY,
        depth_of_field: None,
        is_viewport: true,
        is_edit_mode: false,
        simplify_effects: false,
        object_matrices: BTreeMap::new(),
    }
}

#[test]
fn new_effects_take_the_reference_defaults_and_unique_names() {
    let mut stack = EffectStack::default();

    stack.add_effect(EffectKind::Blur);
    stack.add_effect(EffectKind::Blur);
    stack.add_effect(EffectKind::Wave);

    assert_eq!(stack.effects[0].name, "Blur");
    assert_eq!(stack.effects[1].name, "Blur.001");
    assert_eq!(stack.effects[2].name, "WaveDistortion");
    assert_eq!(stack.effects[0].read("samples"), Some(PropertyValue::Int(8)));
    assert_eq!(stack.effects[0].read("size"), Some(PropertyValue::Floats(vec![50.0, 50.0])));
    assert!(!stack.effects[0].show_in_editmode);
}

#[test]
fn copying_inserts_after_and_moving_follows_the_stack_order() {
    let mut stack = EffectStack::default();

    stack.add_effect(EffectKind::Rim);
    stack.add_effect(EffectKind::Glow);

    let copied = stack.copy_effect("Rim").expect("copy");

    assert_eq!(copied, 1);
    assert_eq!(stack.effects[1].name, "Rim.001");
    stack.move_effect_to_index("Glow", 0).expect("move");
    assert_eq!(stack.effects[0].name, "Glow");
    assert!(stack.move_effect_to_index("Glow", 3).is_err());
    assert!(!stack.move_effect_up("Glow").expect("up"));
}

#[test]
fn settings_are_written_by_their_identifier() {
    let mut effect = ShaderEffect::with_defaults(EffectKind::Colorize);

    assert!(effect.write("mode", &PropertyValue::Choice("DUOTONE".to_owned())));
    assert!(effect.write("factor", &PropertyValue::Float(0.25)));
    assert!(!effect.write("mode", &PropertyValue::Choice("NOPE".to_owned())));
    assert_eq!(effect.read("mode"), Some(PropertyValue::Choice("DUOTONE".to_owned())));
    assert!(
        matches!(effect.settings, EffectSettings::Colorize(ColorizeSettings { factor, .. }) if (factor - 0.25).abs() < TOLERANCE)
    );
}

#[test]
fn flip_mirrors_the_layer_horizontally() {
    let mut rgba = vec![Vec4::ZERO; 4];

    rgba[0] = Vec4::new(1.0, 0.0, 0.0, 1.0);

    let buffer = LayerBuffer::from_straight_rgba(2, 2, &rgba);
    let stack = EffectStack {
        effects: vec![ShaderEffect {
            settings: EffectSettings::Flip(FlipSettings::default()),
            ..ShaderEffect::with_defaults(EffectKind::Flip)
        }],
    };
    let flipped = rendered_with_effects(buffer, &stack, &camera_view()).straight_rgba();

    assert!((flipped[1].x - 1.0).abs() < 0.01, "{flipped:?}");
    assert!(flipped[0].w < 0.01);
}

#[test]
fn grayscale_uses_rec_709_luma() {
    let buffer = LayerBuffer::from_straight_rgba(1, 1, &[Vec4::new(0.0, 0.0, 1.0, 1.0)]);
    let mut colorize = ColorizeSettings { mode: ColorizeMode::Grayscale, factor: 1.0, ..ColorizeSettings::default() };
    let stack = EffectStack {
        effects: vec![ShaderEffect {
            settings: EffectSettings::Colorize(colorize.clone()),
            ..ShaderEffect::with_defaults(EffectKind::Colorize)
        }],
    };
    let grey = rendered_with_effects(buffer, &stack, &camera_view()).straight_rgba();

    assert!((grey[0].x - 0.0722).abs() < 1e-3, "{grey:?}");
    colorize.factor = 0.0;
    assert!(colorize.factor.abs() < TOLERANCE);
}

#[test]
fn glow_second_pass_uses_the_vertical_size() {
    let glow = GlowSettings { size: [40.0, 4.0], samples: 16, ..GlowSettings::default() };
    let passes = effect_passes(&EffectSettings::Glow(glow), &camera_view());

    assert_eq!(passes.len(), 2);
    assert_eq!(passes[1].blend, PassBlend::AlphaPremultiplied);

    match passes[1].shader {
        PassShader::Glow(second) => assert_eq!(second.sample_count, 4),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn the_gaussian_weight_matches_the_shader() {
    assert!((gaussian_weight(0.0) - 1.0).abs() < TOLERANCE);
    assert!((gaussian_weight(1.0) - (-1.0f32 / (2.0 * 0.35 * 0.35)).exp()).abs() < TOLERANCE);
}

#[test]
fn a_square_fill_makes_two_triangles() {
    let mut strokes = CurvesGeometry::from_sizes(&[4]);

    strokes.positions_mut().copy_from_slice(&[Vec3::ZERO, Vec3::X, Vec3::new(1.0, 1.0, 0.0), Vec3::Y]);
    strokes.ensure("fill_id", AttributeDomain::Curve, AttributeType::Int, 1).values = AttributeValues::Int(vec![1]);

    let fills = triangulated_fills(&strokes);

    assert_eq!(fills.len(), 1);
    assert_eq!(fills[0].triangles.len(), 2);
}
