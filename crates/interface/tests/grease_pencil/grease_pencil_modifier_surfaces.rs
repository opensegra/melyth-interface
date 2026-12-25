#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ReferenceDefault {
    Flag(bool),
    Number { whole: Option<i64>, real: f64 },
    Choice(&'static str),
    Unrecorded,
}

#[derive(Clone, Copy, Debug)]
pub struct SurfaceProperty {
    pub name: &'static str,
    pub stored_kind: bool,
    pub fresh_default: ReferenceDefault,
}

#[derive(Clone, Copy, Debug)]
pub struct ModifierSurface {
    pub struct_name: &'static str,
    pub properties: &'static [SurfaceProperty],
}

const GREASE_PENCIL_OPACITY_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "color_factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
    SurfaceProperty { name: "color_mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("BOTH") },
    SurfaceProperty {
        name: "hardness_factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
    SurfaceProperty { name: "use_uniform_opacity", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_weight_as_factor", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
];

const GREASE_PENCIL_COLOR_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty { name: "color_mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("BOTH") },
    SurfaceProperty {
        name: "hue",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.5 },
    },
    SurfaceProperty {
        name: "saturation",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
    SurfaceProperty {
        name: "value",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
];

const GREASE_PENCIL_TINT_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty { name: "color", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "color_mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("BOTH") },
    SurfaceProperty { name: "color_ramp", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.5 },
    },
    SurfaceProperty { name: "object", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "radius",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
    SurfaceProperty { name: "tint_mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("UNIFORM") },
    SurfaceProperty { name: "use_weight_as_factor", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
];

const GREASE_PENCIL_TEXTURE_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "alignment_rotation",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty { name: "fill_offset", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "fill_rotation",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "fill_scale",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
    SurfaceProperty {
        name: "fit_method",
        stored_kind: true,
        fresh_default: ReferenceDefault::Choice("CONSTANT_LENGTH"),
    },
    SurfaceProperty { name: "mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("STROKE") },
    SurfaceProperty {
        name: "uv_offset",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "uv_scale",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
];

const GREASE_PENCIL_THICK_MODIFIER_DATA_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "thickness",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.019999999552965164 },
    },
    SurfaceProperty {
        name: "thickness_factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
    SurfaceProperty { name: "use_uniform_thickness", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_weight_factor", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
];

const GREASE_PENCIL_SMOOTH_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
    SurfaceProperty {
        name: "step",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(1), real: 1.0 },
    },
    SurfaceProperty { name: "use_edit_position", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
    SurfaceProperty { name: "use_edit_strength", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_edit_thickness", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_edit_uv", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_keep_shape", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_smooth_ends", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
];

const GREASE_PENCIL_OFFSET_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty { name: "location", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "offset_mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("RANDOM") },
    SurfaceProperty { name: "rotation", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "scale", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "seed",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(0), real: 0.0 },
    },
    SurfaceProperty { name: "stroke_location", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "stroke_rotation", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "stroke_scale", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "stroke_start_offset",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(0), real: 0.0 },
    },
    SurfaceProperty {
        name: "stroke_step",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(1), real: 1.0 },
    },
    SurfaceProperty {
        name: "use_uniform_random_scale",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(false),
    },
];

const GREASE_PENCIL_NOISE_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.5 },
    },
    SurfaceProperty {
        name: "factor_strength",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "factor_thickness",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "factor_uvs",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "noise_offset",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "noise_scale",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty { name: "random_mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("STEP") },
    SurfaceProperty {
        name: "seed",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(1), real: 1.0 },
    },
    SurfaceProperty {
        name: "step",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(4), real: 4.0 },
    },
    SurfaceProperty { name: "use_random", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
];

const GREASE_PENCIL_MIRROR_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty { name: "object", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "use_axis_x", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
    SurfaceProperty { name: "use_axis_y", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_axis_z", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
];

const GREASE_PENCIL_LATTICE_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty { name: "object", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "strength",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
];

const GREASE_PENCIL_HOOK_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty { name: "center", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "falloff_radius",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty { name: "falloff_type", stored_kind: true, fresh_default: ReferenceDefault::Choice("SMOOTH") },
    SurfaceProperty { name: "matrix_inverse", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "object", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "strength",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.5 },
    },
    SurfaceProperty { name: "subtarget", stored_kind: true, fresh_default: ReferenceDefault::Choice("") },
    SurfaceProperty { name: "use_falloff_uniform", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
];

const GREASE_PENCIL_ARMATURE_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty { name: "object", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "use_bone_envelopes", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty {
        name: "use_deform_preserve_volume",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(false),
    },
    SurfaceProperty { name: "use_vertex_groups", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
];

const GREASE_PENCIL_SHRINKWRAP_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty { name: "auxiliary_target", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "cull_face", stored_kind: true, fresh_default: ReferenceDefault::Choice("OFF") },
    SurfaceProperty {
        name: "offset",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.05000000074505806 },
    },
    SurfaceProperty {
        name: "project_limit",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "smooth_factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.05000000074505806 },
    },
    SurfaceProperty {
        name: "smooth_step",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(1), real: 1.0 },
    },
    SurfaceProperty {
        name: "subsurf_levels",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(0), real: 0.0 },
    },
    SurfaceProperty { name: "target", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "use_invert_cull", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_negative_direction", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_positive_direction", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
    SurfaceProperty { name: "use_project_x", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_project_y", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_project_z", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty {
        name: "wrap_method",
        stored_kind: true,
        fresh_default: ReferenceDefault::Choice("NEAREST_SURFACEPOINT"),
    },
    SurfaceProperty { name: "wrap_mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("ON_SURFACE") },
];

const GREASE_PENCIL_WEIGHT_ANGLE_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "angle",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty { name: "axis", stored_kind: true, fresh_default: ReferenceDefault::Choice("Y") },
    SurfaceProperty {
        name: "minimum_weight",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty { name: "space", stored_kind: true, fresh_default: ReferenceDefault::Choice("LOCAL") },
    SurfaceProperty { name: "target_vertex_group", stored_kind: true, fresh_default: ReferenceDefault::Choice("") },
    SurfaceProperty { name: "use_invert_output", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_multiply", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
];

const GREASE_PENCIL_WEIGHT_PROXIMITY_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "distance_end",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 20.0 },
    },
    SurfaceProperty {
        name: "distance_start",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "minimum_weight",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty { name: "object", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "target_vertex_group", stored_kind: true, fresh_default: ReferenceDefault::Choice("") },
    SurfaceProperty { name: "use_invert_output", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_multiply", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
];

const GREASE_PENCIL_SUBDIV_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "level",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(1), real: 1.0 },
    },
    SurfaceProperty {
        name: "subdivision_type",
        stored_kind: true,
        fresh_default: ReferenceDefault::Choice("CATMULL_CLARK"),
    },
];

const GREASE_PENCIL_SIMPLIFY_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "distance",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.10000000149011612 },
    },
    SurfaceProperty {
        name: "factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "length",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.10000000149011612 },
    },
    SurfaceProperty { name: "mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("FIXED") },
    SurfaceProperty {
        name: "sharp_threshold",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "step",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(1), real: 1.0 },
    },
];

const GREASE_PENCIL_MULTIPLY_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "distance",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.10000000149011612 },
    },
    SurfaceProperty {
        name: "duplicates",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(3), real: 3.0 },
    },
    SurfaceProperty {
        name: "fading_center",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.5 },
    },
    SurfaceProperty {
        name: "fading_opacity",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.5 },
    },
    SurfaceProperty {
        name: "fading_thickness",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.5 },
    },
    SurfaceProperty {
        name: "offset",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty { name: "use_fade", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
];

const GREASE_PENCIL_ARRAY_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty { name: "constant_offset", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "count",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(2), real: 2.0 },
    },
    SurfaceProperty { name: "offset_object", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "random_offset", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "random_rotation", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "random_scale", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "relative_offset", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "replace_material",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(0), real: 0.0 },
    },
    SurfaceProperty {
        name: "seed",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(1), real: 1.0 },
    },
    SurfaceProperty { name: "use_constant_offset", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_object_offset", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_relative_offset", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
    SurfaceProperty {
        name: "use_uniform_random_scale",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(false),
    },
];

const GREASE_PENCIL_DASH_MODIFIER_DATA_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "dash_offset",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(0), real: 0.0 },
    },
    SurfaceProperty {
        name: "segment_active_index",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(0), real: 0.0 },
    },
    SurfaceProperty { name: "segments", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
];

const GREASE_PENCIL_LENGTH_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "end_factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.10000000149011612 },
    },
    SurfaceProperty {
        name: "end_length",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.10000000149011612 },
    },
    SurfaceProperty { name: "invert_curvature", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty {
        name: "max_angle",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 2.96705961227417 },
    },
    SurfaceProperty { name: "mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("RELATIVE") },
    SurfaceProperty {
        name: "overshoot_factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.10000000149011612 },
    },
    SurfaceProperty {
        name: "point_density",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 30.0 },
    },
    SurfaceProperty {
        name: "random_end_factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "random_offset",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "random_start_factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "seed",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(0), real: 0.0 },
    },
    SurfaceProperty {
        name: "segment_influence",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "start_factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.10000000149011612 },
    },
    SurfaceProperty {
        name: "start_length",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.10000000149011612 },
    },
    SurfaceProperty {
        name: "step",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(4), real: 4.0 },
    },
    SurfaceProperty { name: "use_curvature", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
    SurfaceProperty { name: "use_random", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
];

const GREASE_PENCIL_ENVELOPE_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "mat_nr",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(-1), real: -1.0 },
    },
    SurfaceProperty { name: "mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("SEGMENTS") },
    SurfaceProperty {
        name: "skip",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(0), real: 0.0 },
    },
    SurfaceProperty {
        name: "spread",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(10), real: 10.0 },
    },
    SurfaceProperty {
        name: "strength",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
    SurfaceProperty {
        name: "thickness",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
];

const GREASE_PENCIL_OUTLINE_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty { name: "object", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "outline_material", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "sample_length",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "subdivision",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(3), real: 3.0 },
    },
    SurfaceProperty {
        name: "thickness",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(1), real: 1.0 },
    },
    SurfaceProperty { name: "use_keep_shape", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
];

const GREASE_PENCIL_BUILD_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "concurrent_time_alignment",
        stored_kind: true,
        fresh_default: ReferenceDefault::Choice("START"),
    },
    SurfaceProperty {
        name: "fade_factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "fade_opacity_strength",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "fade_thickness_strength",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "frame_end",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 125.0 },
    },
    SurfaceProperty {
        name: "frame_start",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
    SurfaceProperty {
        name: "length",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 100.0 },
    },
    SurfaceProperty { name: "mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("SEQUENTIAL") },
    SurfaceProperty { name: "object", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "percentage_factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "speed_factor",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.2000000476837158 },
    },
    SurfaceProperty {
        name: "speed_maxgap",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.5 },
    },
    SurfaceProperty {
        name: "start_delay",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty { name: "target_vertex_group", stored_kind: true, fresh_default: ReferenceDefault::Choice("") },
    SurfaceProperty { name: "time_mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("FRAMES") },
    SurfaceProperty { name: "transition", stored_kind: true, fresh_default: ReferenceDefault::Choice("GROW") },
    SurfaceProperty { name: "use_fading", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_percentage", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty {
        name: "use_restrict_frame_range",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(false),
    },
];

const GREASE_PENCIL_TIME_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "frame_end",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(250), real: 250.0 },
    },
    SurfaceProperty {
        name: "frame_scale",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
    SurfaceProperty {
        name: "frame_start",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(1), real: 1.0 },
    },
    SurfaceProperty { name: "mode", stored_kind: true, fresh_default: ReferenceDefault::Choice("NORMAL") },
    SurfaceProperty {
        name: "offset",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(1), real: 1.0 },
    },
    SurfaceProperty {
        name: "segment_active_index",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(0), real: 0.0 },
    },
    SurfaceProperty { name: "segments", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "use_custom_frame_range", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_keep_loop", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
];

const GREASE_PENCIL_LINEART_MODIFIER_PROPERTIES: &[SurfaceProperty] = &[
    SurfaceProperty {
        name: "chaining_image_threshold",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0010000000474974513 },
    },
    SurfaceProperty {
        name: "crease_threshold",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 2.4434609413146973 },
    },
    SurfaceProperty { name: "fill_strokes", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty {
        name: "invert_source_vertex_group",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(false),
    },
    SurfaceProperty { name: "is_baked", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty {
        name: "level_end",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(0), real: 0.0 },
    },
    SurfaceProperty {
        name: "level_start",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: Some(0), real: 0.0 },
    },
    SurfaceProperty { name: "light_contour_object", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "opacity",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 1.0 },
    },
    SurfaceProperty {
        name: "overscan",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.10000000149011612 },
    },
    SurfaceProperty {
        name: "radius",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0024999999441206455 },
    },
    SurfaceProperty {
        name: "shadow_camera_far",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 200.0 },
    },
    SurfaceProperty {
        name: "shadow_camera_near",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.10000000149011612 },
    },
    SurfaceProperty {
        name: "shadow_camera_size",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 200.0 },
    },
    SurfaceProperty {
        name: "shadow_region_filtering",
        stored_kind: true,
        fresh_default: ReferenceDefault::Choice("NONE"),
    },
    SurfaceProperty {
        name: "silhouette_filtering",
        stored_kind: true,
        fresh_default: ReferenceDefault::Choice("NONE"),
    },
    SurfaceProperty {
        name: "smooth_tolerance",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty { name: "source_camera", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "source_collection", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "source_object", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "source_type", stored_kind: true, fresh_default: ReferenceDefault::Choice("COLLECTION") },
    SurfaceProperty { name: "source_vertex_group", stored_kind: true, fresh_default: ReferenceDefault::Choice("") },
    SurfaceProperty {
        name: "split_angle",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.0 },
    },
    SurfaceProperty {
        name: "stroke_depth_offset",
        stored_kind: true,
        fresh_default: ReferenceDefault::Number { whole: None, real: 0.05000000074505806 },
    },
    SurfaceProperty { name: "target_layer", stored_kind: true, fresh_default: ReferenceDefault::Choice("") },
    SurfaceProperty { name: "target_material", stored_kind: false, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "use_back_face_culling", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_cache", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty {
        name: "use_clip_plane_boundaries",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(true),
    },
    SurfaceProperty { name: "use_contour", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
    SurfaceProperty { name: "use_crease", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
    SurfaceProperty { name: "use_crease_on_sharp", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
    SurfaceProperty { name: "use_crease_on_smooth", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_custom_camera", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_detail_preserve", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_edge_mark", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
    SurfaceProperty { name: "use_edge_overlap", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_face_mark", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty {
        name: "use_face_mark_boundaries",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(false),
    },
    SurfaceProperty { name: "use_face_mark_invert", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty {
        name: "use_face_mark_keep_contour",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(true),
    },
    SurfaceProperty { name: "use_fuzzy_all", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty {
        name: "use_fuzzy_intersections",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(false),
    },
    SurfaceProperty {
        name: "use_geometry_space_chain",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(false),
    },
    SurfaceProperty {
        name: "use_image_boundary_trimming",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(false),
    },
    SurfaceProperty { name: "use_intersection", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
    SurfaceProperty { name: "use_intersection_mask", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty { name: "use_intersection_match", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_invert_collection", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_invert_silhouette", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_light_contour", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_loose", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
    SurfaceProperty { name: "use_loose_as_contour", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_loose_edge_chain", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_material", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_material_mask", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_material_mask_bits", stored_kind: true, fresh_default: ReferenceDefault::Unrecorded },
    SurfaceProperty {
        name: "use_material_mask_match",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(false),
    },
    SurfaceProperty { name: "use_multiple_levels", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "use_object_instances", stored_kind: true, fresh_default: ReferenceDefault::Flag(true) },
    SurfaceProperty {
        name: "use_offset_towards_custom_camera",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(false),
    },
    SurfaceProperty {
        name: "use_output_vertex_group_match_by_name",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(true),
    },
    SurfaceProperty {
        name: "use_overlap_edge_type_support",
        stored_kind: true,
        fresh_default: ReferenceDefault::Flag(false),
    },
    SurfaceProperty { name: "use_shadow", stored_kind: true, fresh_default: ReferenceDefault::Flag(false) },
    SurfaceProperty { name: "vertex_group", stored_kind: true, fresh_default: ReferenceDefault::Choice("") },
];

pub const MODIFIER_SURFACES: &[ModifierSurface] = &[
    ModifierSurface {
        struct_name: "GreasePencilOpacityModifier",
        properties: GREASE_PENCIL_OPACITY_MODIFIER_PROPERTIES,
    },
    ModifierSurface { struct_name: "GreasePencilColorModifier", properties: GREASE_PENCIL_COLOR_MODIFIER_PROPERTIES },
    ModifierSurface { struct_name: "GreasePencilTintModifier", properties: GREASE_PENCIL_TINT_MODIFIER_PROPERTIES },
    ModifierSurface {
        struct_name: "GreasePencilTextureModifier",
        properties: GREASE_PENCIL_TEXTURE_MODIFIER_PROPERTIES,
    },
    ModifierSurface {
        struct_name: "GreasePencilThickModifierData",
        properties: GREASE_PENCIL_THICK_MODIFIER_DATA_PROPERTIES,
    },
    ModifierSurface { struct_name: "GreasePencilSmoothModifier", properties: GREASE_PENCIL_SMOOTH_MODIFIER_PROPERTIES },
    ModifierSurface { struct_name: "GreasePencilOffsetModifier", properties: GREASE_PENCIL_OFFSET_MODIFIER_PROPERTIES },
    ModifierSurface { struct_name: "GreasePencilNoiseModifier", properties: GREASE_PENCIL_NOISE_MODIFIER_PROPERTIES },
    ModifierSurface { struct_name: "GreasePencilMirrorModifier", properties: GREASE_PENCIL_MIRROR_MODIFIER_PROPERTIES },
    ModifierSurface {
        struct_name: "GreasePencilLatticeModifier",
        properties: GREASE_PENCIL_LATTICE_MODIFIER_PROPERTIES,
    },
    ModifierSurface { struct_name: "GreasePencilHookModifier", properties: GREASE_PENCIL_HOOK_MODIFIER_PROPERTIES },
    ModifierSurface {
        struct_name: "GreasePencilArmatureModifier",
        properties: GREASE_PENCIL_ARMATURE_MODIFIER_PROPERTIES,
    },
    ModifierSurface {
        struct_name: "GreasePencilShrinkwrapModifier",
        properties: GREASE_PENCIL_SHRINKWRAP_MODIFIER_PROPERTIES,
    },
    ModifierSurface {
        struct_name: "GreasePencilWeightAngleModifier",
        properties: GREASE_PENCIL_WEIGHT_ANGLE_MODIFIER_PROPERTIES,
    },
    ModifierSurface {
        struct_name: "GreasePencilWeightProximityModifier",
        properties: GREASE_PENCIL_WEIGHT_PROXIMITY_MODIFIER_PROPERTIES,
    },
    ModifierSurface { struct_name: "GreasePencilSubdivModifier", properties: GREASE_PENCIL_SUBDIV_MODIFIER_PROPERTIES },
    ModifierSurface {
        struct_name: "GreasePencilSimplifyModifier",
        properties: GREASE_PENCIL_SIMPLIFY_MODIFIER_PROPERTIES,
    },
    ModifierSurface {
        struct_name: "GreasePencilMultiplyModifier",
        properties: GREASE_PENCIL_MULTIPLY_MODIFIER_PROPERTIES,
    },
    ModifierSurface { struct_name: "GreasePencilArrayModifier", properties: GREASE_PENCIL_ARRAY_MODIFIER_PROPERTIES },
    ModifierSurface {
        struct_name: "GreasePencilDashModifierData",
        properties: GREASE_PENCIL_DASH_MODIFIER_DATA_PROPERTIES,
    },
    ModifierSurface { struct_name: "GreasePencilLengthModifier", properties: GREASE_PENCIL_LENGTH_MODIFIER_PROPERTIES },
    ModifierSurface {
        struct_name: "GreasePencilEnvelopeModifier",
        properties: GREASE_PENCIL_ENVELOPE_MODIFIER_PROPERTIES,
    },
    ModifierSurface {
        struct_name: "GreasePencilOutlineModifier",
        properties: GREASE_PENCIL_OUTLINE_MODIFIER_PROPERTIES,
    },
    ModifierSurface { struct_name: "GreasePencilBuildModifier", properties: GREASE_PENCIL_BUILD_MODIFIER_PROPERTIES },
    ModifierSurface { struct_name: "GreasePencilTimeModifier", properties: GREASE_PENCIL_TIME_MODIFIER_PROPERTIES },
    ModifierSurface {
        struct_name: "GreasePencilLineartModifier",
        properties: GREASE_PENCIL_LINEART_MODIFIER_PROPERTIES,
    },
];
