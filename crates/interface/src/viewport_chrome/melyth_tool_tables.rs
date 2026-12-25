use melyth_screen_values::screen_layout::edit_curve_tools::EditCurveTools;

use crate::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use crate::viewport_chrome::tool_slots::{ToolEntry, ToolGroup, ToolSlot};

#[derive(Clone, Copy)]
struct ToolDefinition {
    title: &'static str,
    icon: &'static str,
    arrives: Option<&'static str>,
    uses_brushes: bool,
}

type ToolRow = &'static [ToolDefinition];

const ANNOTATION_ARRIVES: &str = "#158";

const fn wired(title: &'static str, icon: &'static str) -> ToolDefinition {
    ToolDefinition { title, icon, arrives: None, uses_brushes: false }
}

const fn brush(title: &'static str, icon: &'static str) -> ToolDefinition {
    ToolDefinition { title, icon, arrives: None, uses_brushes: true }
}

const fn annotation(title: &'static str, icon: &'static str) -> ToolDefinition {
    ToolDefinition { title, icon, arrives: Some(ANNOTATION_ARRIVES), uses_brushes: false }
}

const SELECT_TOOLS: ToolRow = &[
    wired("Tweak", "ops.generic.select"),
    wired("Select Box", "ops.generic.select_box"),
    wired("Select Circle", "ops.generic.select_circle"),
    wired("Select Lasso", "ops.generic.select_lasso"),
];
const CURSOR_TOOL: ToolRow = &[wired("Cursor", "ops.generic.cursor")];
const MOVE_TOOL: ToolRow = &[wired("Move", "ops.transform.translate")];
const ROTATE_TOOL: ToolRow = &[wired("Rotate", "ops.transform.rotate")];
const SCALE_TOOLS: ToolRow =
    &[wired("Scale", "ops.transform.resize"), wired("Scale Cage", "ops.transform.resize.cage")];
const TRANSFORM_TOOL: ToolRow = &[wired("Transform", "ops.transform.transform")];
const ANNOTATE_TOOLS: ToolRow = &[
    annotation("Annotate", "ops.gpencil.draw"),
    annotation("Annotate Line", "ops.gpencil.draw.line"),
    annotation("Annotate Polygon", "ops.gpencil.draw.poly"),
    annotation("Annotate Eraser", "ops.gpencil.draw.eraser"),
];
const MEASURE_TOOL: ToolRow = &[wired("Measure", "ops.view3d.ruler")];
const ADD_TOOLS: ToolRow = &[
    wired("Add Cube", "ops.mesh.primitive_cube_add_gizmo"),
    wired("Add Cone", "ops.mesh.primitive_cone_add_gizmo"),
    wired("Add Cylinder", "ops.mesh.primitive_cylinder_add_gizmo"),
    wired("Add UV Sphere", "ops.mesh.primitive_sphere_add_gizmo"),
    wired("Add Ico Sphere", "ops.mesh.primitive_sphere_add_gizmo"),
];
const POSE_TOOLS: ToolRow =
    &[wired("Breakdowner", "ops.pose.breakdowner"), wired("Push", "ops.pose.push"), wired("Relax", "ops.pose.relax")];
const EXTRUDE_TOOLS: ToolRow = &[
    wired("Extrude Region", "ops.mesh.extrude_region_move"),
    wired("Extrude Manifold", "ops.mesh.extrude_manifold"),
    wired("Extrude Along Normals", "ops.mesh.extrude_region_shrink_fatten"),
    wired("Extrude Individual", "ops.mesh.extrude_faces_move"),
    wired("Extrude to Cursor", "ops.mesh.dupli_extrude_cursor"),
];
const INSET_TOOL: ToolRow = &[wired("Inset Faces", "ops.mesh.inset")];
const BEVEL_TOOL: ToolRow = &[wired("Bevel", "ops.mesh.bevel")];
const LOOP_CUT_TOOLS: ToolRow =
    &[wired("Loop Cut", "ops.mesh.loopcut_slide"), wired("Offset Edge Loop Cut", "ops.mesh.offset_edge_loops_slide")];
const KNIFE_TOOLS: ToolRow = &[wired("Knife", "ops.mesh.knife_tool"), wired("Bisect", "ops.mesh.bisect")];
const POLY_BUILD_TOOL: ToolRow = &[wired("Poly Build", "ops.mesh.polybuild_hover")];
const SPIN_TOOL: ToolRow = &[wired("Spin", "ops.mesh.spin")];
const SMOOTH_TOOLS: ToolRow =
    &[wired("Smooth", "ops.mesh.vertices_smooth"), wired("Randomize", "ops.transform.vertex_random")];
const SLIDE_TOOLS: ToolRow =
    &[wired("Edge Slide", "ops.transform.edge_slide"), wired("Vertex Slide", "ops.transform.vert_slide")];
const SHRINK_TOOLS: ToolRow =
    &[wired("Shrink/Fatten", "ops.transform.shrink_fatten"), wired("Push/Pull", "ops.transform.push_pull")];
const SHEAR_TOOLS: ToolRow = &[wired("Shear", "ops.transform.shear"), wired("To Sphere", "ops.transform.tosphere")];
const SHEAR_TOOL: ToolRow = &[wired("Shear", "ops.transform.shear")];
const RIP_TOOLS: ToolRow = &[wired("Rip Region", "ops.mesh.rip"), wired("Rip Edge", "ops.mesh.rip_edge")];
const ROLL_TOOL: ToolRow = &[wired("Roll", "ops.armature.bone.roll")];
const BONE_SIZE_TOOLS: ToolRow =
    &[wired("Bone Size", "ops.transform.bone_size"), wired("Bone Envelope", "ops.transform.bone_envelope")];
const BONE_EXTRUDE_TOOLS: ToolRow =
    &[wired("Extrude", "ops.armature.extrude_move"), wired("Extrude to Cursor", "ops.armature.extrude_cursor")];

const DEFAULT_GROUPS: &[&[ToolRow]] = &[
    &[SELECT_TOOLS, CURSOR_TOOL],
    &[MOVE_TOOL, ROTATE_TOOL, SCALE_TOOLS, TRANSFORM_TOOL],
    &[ANNOTATE_TOOLS, MEASURE_TOOL],
];
const OBJECT_GROUPS: &[&[ToolRow]] = &[&[ADD_TOOLS], &[POSE_TOOLS]];
const POSE_GROUPS: &[&[ToolRow]] = &[&[POSE_TOOLS]];
const SCULPT_CURVES_BRUSH_TOOL: ToolRow = &[brush("Brush", "brush.sculpt")];
const SCULPT_CURVES_SELECTION_PAINT_TOOL: ToolRow = &[brush("Selection Paint", "ops.generic.select_paint")];
const SCULPT_CURVES_DENSITY_TOOL: ToolRow = &[brush("Density", "ops.curves.sculpt_density")];
const SCULPT_CURVES_ADD_TOOL: ToolRow = &[brush("Add", "ops.curves.sculpt_add")];
const SCULPT_CURVES_DELETE_TOOL: ToolRow = &[brush("Delete", "ops.curves.sculpt_delete")];
const SCULPT_CURVES_GROUPS: &[&[ToolRow]] = &[
    &[
        SCULPT_CURVES_BRUSH_TOOL,
        SCULPT_CURVES_SELECTION_PAINT_TOOL,
        SCULPT_CURVES_DENSITY_TOOL,
        SCULPT_CURVES_ADD_TOOL,
        SCULPT_CURVES_DELETE_TOOL,
    ],
    &[ANNOTATE_TOOLS],
];
const EDIT_MESH_GROUPS: &[&[ToolRow]] = &[
    &[ADD_TOOLS],
    &[
        EXTRUDE_TOOLS,
        INSET_TOOL,
        BEVEL_TOOL,
        LOOP_CUT_TOOLS,
        KNIFE_TOOLS,
        POLY_BUILD_TOOL,
        SPIN_TOOL,
        SMOOTH_TOOLS,
        SLIDE_TOOLS,
        SHRINK_TOOLS,
        SHEAR_TOOLS,
        RIP_TOOLS,
    ],
];
const SELECT_TEXT_TOOL: ToolRow = &[wired("Select Text", "ops.generic.select_box")];
const EDIT_TEXT_GROUPS: &[&[ToolRow]] = &[&[SELECT_TEXT_TOOL, CURSOR_TOOL], &[ANNOTATE_TOOLS, MEASURE_TOOL]];
const EDIT_ARMATURE_GROUPS: &[&[ToolRow]] = &[&[ROLL_TOOL, BONE_SIZE_TOOLS], &[BONE_EXTRUDE_TOOLS, SHEAR_TOOL]];

const PAINT_MODE_ARRIVES: &str = "#141";

const PARTICLE_EDIT_ARRIVES: &str = "#155";
const GREASE_PENCIL_ARRIVES: &str = "#158";

const fn arriving(title: &'static str, icon: &'static str) -> ToolDefinition {
    ToolDefinition { title, icon, arrives: Some(PAINT_MODE_ARRIVES), uses_brushes: false }
}

const fn particle_brush(title: &'static str, icon: &'static str) -> ToolDefinition {
    ToolDefinition { title, icon, arrives: Some(PARTICLE_EDIT_ARRIVES), uses_brushes: true }
}

const fn particle_select(title: &'static str, icon: &'static str) -> ToolDefinition {
    ToolDefinition { title, icon, arrives: Some(PARTICLE_EDIT_ARRIVES), uses_brushes: false }
}

const fn stroke_brush(title: &'static str, icon: &'static str) -> ToolDefinition {
    ToolDefinition { title, icon, arrives: Some(GREASE_PENCIL_ARRIVES), uses_brushes: true }
}

const fn stroke_tool(title: &'static str, icon: &'static str) -> ToolDefinition {
    ToolDefinition { title, icon, arrives: Some(GREASE_PENCIL_ARRIVES), uses_brushes: false }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToolModeFacts {
    pub dynamic_topology: bool,
    pub multires: bool,
    pub face_mask: bool,
    pub vertex_mask: bool,
    pub posing: bool,
}

const SCULPT_BRUSH_TOOLS: &[ToolRow] = &[
    &[brush("Brush", "brush.sculpt")],
    &[brush("Paint", "brush.sculpt.paint")],
    &[brush("Mask", "brush.sculpt.mask")],
    &[brush("Draw Face Sets", "brush.sculpt.draw_face_sets")],
];
const DENSITY_TOOL: ToolRow = &[brush("Density", "brush.sculpt.simplify")];
const MULTIRES_TOOLS: &[ToolRow] = &[
    &[brush("Multires Displacement Eraser", "brush.sculpt.displacement_eraser")],
    &[brush("Multires Displacement Smear", "brush.sculpt.displacement_smear")],
];
const MASK_GESTURE_TOOLS: ToolRow = &[
    wired("Box Mask", "ops.sculpt.border_mask"),
    wired("Lasso Mask", "ops.sculpt.lasso_mask"),
    wired("Line Mask", "ops.sculpt.line_mask"),
    wired("Polyline Mask", "ops.sculpt.polyline_mask"),
];
const HIDE_GESTURE_TOOLS: ToolRow = &[
    wired("Box Hide", "ops.sculpt.border_hide"),
    wired("Lasso Hide", "ops.sculpt.lasso_hide"),
    wired("Line Hide", "ops.sculpt.line_hide"),
    wired("Polyline Hide", "ops.sculpt.polyline_hide"),
];
const FACE_SET_GESTURE_TOOLS: ToolRow = &[
    wired("Box Face Set", "ops.sculpt.border_face_set"),
    wired("Lasso Face Set", "ops.sculpt.lasso_face_set"),
    wired("Line Face Set", "ops.sculpt.line_face_set"),
    wired("Polyline Face Set", "ops.sculpt.polyline_face_set"),
];
const TRIM_GESTURE_TOOLS: ToolRow = &[
    wired("Box Trim", "ops.sculpt.box_trim"),
    wired("Lasso Trim", "ops.sculpt.lasso_trim"),
    wired("Line Trim", "ops.sculpt.line_trim"),
    wired("Polyline Trim", "ops.sculpt.polyline_trim"),
];
const LINE_PROJECT_TOOL: ToolRow = &[wired("Line Project", "ops.sculpt.line_project")];
const SCULPT_FILTER_TOOLS: &[ToolRow] = &[
    &[wired("Mesh Filter", "ops.sculpt.mesh_filter")],
    &[wired("Cloth Filter", "ops.sculpt.cloth_filter")],
    &[wired("Color Filter", "ops.sculpt.color_filter")],
];
const SCULPT_FACE_SET_TOOLS: &[ToolRow] =
    &[&[wired("Edit Face Set", "ops.sculpt.face_set_edit")], &[wired("Mask by Color", "ops.sculpt.mask_by_color")]];
const SCULPT_TRANSFORM_TOOLS: &[ToolRow] = &[
    &[wired("Move", "ops.transform.translate")],
    &[wired("Rotate", "ops.transform.rotate")],
    &[wired("Scale", "ops.transform.resize")],
    &[wired("Transform", "ops.transform.transform")],
];
const TEXTURE_PAINT_TOOLS: &[ToolRow] = &[
    &[brush("Brush", "brush.generic")],
    &[brush("Blur", "brush.paint_texture.soften")],
    &[brush("Smear", "brush.paint_texture.smear")],
    &[brush("Clone", "brush.paint_texture.clone")],
    &[brush("Fill", "brush.paint_texture.fill")],
    &[brush("Mask", "brush.paint_texture.mask")],
];
const VERTEX_PAINT_TOOLS: &[ToolRow] = &[
    &[brush("Brush", "brush.generic")],
    &[brush("Blur", "brush.paint_vertex.blur")],
    &[brush("Average", "brush.paint_vertex.average")],
    &[brush("Smear", "brush.paint_vertex.smear")],
];
const WEIGHT_PAINT_TOOLS: &[ToolRow] = &[
    &[brush("Brush", "brush.generic")],
    &[brush("Blur", "brush.paint_weight.blur")],
    &[brush("Average", "brush.paint_weight.average")],
    &[brush("Smear", "brush.paint_weight.smear")],
    &[wired("Gradient", "ops.paint.weight_gradient")],
];
const SAMPLE_WEIGHT_TOOLS: ToolRow =
    &[wired("Sample Weight", "ops.paint.weight_sample"), wired("Sample Vertex Group", "ops.paint.weight_sample_group")];
const MASKED_SELECT_TOOLS: ToolRow = &[
    arriving("Tweak", "ops.generic.select"),
    arriving("Select Box", "ops.generic.select_box"),
    arriving("Select Circle", "ops.generic.select_circle"),
    arriving("Select Lasso", "ops.generic.select_lasso"),
];
const PARTICLE_SELECT_TOOLS: ToolRow = &[
    particle_select("Tweak", "ops.generic.select"),
    particle_select("Select Box", "ops.generic.select_box"),
    particle_select("Select Circle", "ops.generic.select_circle"),
    particle_select("Select Lasso", "ops.generic.select_lasso"),
];
const PARTICLE_BRUSH_TOOLS: &[ToolRow] = &[
    &[particle_brush("Comb", "brush.particle.comb")],
    &[particle_brush("Smooth", "brush.particle.smooth")],
    &[particle_brush("Add", "brush.particle.add")],
    &[particle_brush("Length", "brush.particle.length")],
    &[particle_brush("Puff", "brush.particle.puff")],
    &[particle_brush("Cut", "brush.particle.cut")],
    &[particle_brush("Weight", "brush.particle.weight")],
];
const PARTICLE_GROUPS: &[&[ToolRow]] = &[&[PARTICLE_SELECT_TOOLS, CURSOR_TOOL]];
const STROKE_PRIMITIVE_TOOLS: ToolRow = &[
    stroke_tool("Box", "ops.gpencil.primitive_box"),
    stroke_tool("Circle", "ops.gpencil.primitive_circle"),
    stroke_tool("Line", "ops.gpencil.primitive_line"),
    stroke_tool("Polyline", "ops.gpencil.primitive_polyline"),
    stroke_tool("Arc", "ops.gpencil.primitive_arc"),
    stroke_tool("Curve", "ops.gpencil.primitive_curve"),
];
const STROKE_PAINT_GROUPS: &[&[ToolRow]] = &[
    &[CURSOR_TOOL],
    &[
        &[stroke_brush("Brush", "brush.draw")],
        &[stroke_brush("Erase", "brush.gpencil_draw.erase")],
        &[stroke_brush("Fill", "brush.gpencil_draw.fill")],
        STROKE_PRIMITIVE_TOOLS,
    ],
    &[&[stroke_tool("Trim", "ops.gpencil.stroke_trim")]],
    &[&[stroke_tool("Eyedropper", "ops.paint.eyedropper_add")]],
    &[&[stroke_tool("Interpolate", "ops.pose.breakdowner")]],
];
const STROKE_SCULPT_GROUPS: &[&[ToolRow]] = &[
    &[&[stroke_brush("Brush", "brush.sculpt")], &[stroke_brush("Clone", "ops.gpencil.sculpt_clone")]],
    &[ANNOTATE_TOOLS],
];
const STROKE_WEIGHT_GROUPS: &[&[ToolRow]] = &[
    &[
        &[stroke_brush("Brush", "brush.generic")],
        &[stroke_brush("Blur", "ops.gpencil.sculpt_blur")],
        &[stroke_brush("Average", "ops.gpencil.sculpt_average")],
        &[stroke_brush("Smear", "ops.gpencil.sculpt_smear")],
    ],
    &[ANNOTATE_TOOLS],
];
const STROKE_VERTEX_GROUPS: &[&[ToolRow]] = &[
    &[
        &[stroke_brush("Brush", "brush.generic")],
        &[stroke_brush("Blur", "brush.paint_vertex.blur")],
        &[stroke_brush("Average", "brush.paint_vertex.average")],
        &[stroke_brush("Smear", "brush.paint_vertex.smear")],
        &[stroke_brush("Replace", "brush.paint_vertex.replace")],
    ],
    &[ANNOTATE_TOOLS],
];
const POSED_WEIGHT_TOOLS: &[&[ToolRow]] = &[
    &[&[arriving("Cursor", "ops.generic.cursor")]],
    &[
        &[arriving("Move", "ops.transform.translate")],
        &[arriving("Rotate", "ops.transform.rotate")],
        &[arriving("Scale", "ops.transform.resize"), arriving("Scale Cage", "ops.transform.resize.cage")],
        &[arriving("Transform", "ops.transform.transform")],
    ],
];

fn sculpt_groups(facts: ToolModeFacts) -> Vec<Vec<ToolRow>> {
    let mut brushes = SCULPT_BRUSH_TOOLS.to_vec();

    if facts.dynamic_topology {
        brushes.push(DENSITY_TOOL);
    }
    if facts.multires {
        brushes.extend(MULTIRES_TOOLS);
    }

    vec![
        brushes,
        vec![ADD_TOOLS],
        vec![MASK_GESTURE_TOOLS, HIDE_GESTURE_TOOLS, FACE_SET_GESTURE_TOOLS, TRIM_GESTURE_TOOLS, LINE_PROJECT_TOOL],
        SCULPT_FILTER_TOOLS.to_vec(),
        SCULPT_FACE_SET_TOOLS.to_vec(),
        SCULPT_TRANSFORM_TOOLS.to_vec(),
        vec![ANNOTATE_TOOLS],
    ]
}

fn painting_groups(brushes: &[ToolRow], shows_select: bool) -> Vec<Vec<ToolRow>> {
    let mut groups = vec![brushes.to_vec()];
    let mut last = Vec::new();

    if shows_select {
        last.push(MASKED_SELECT_TOOLS);
    }

    last.push(ANNOTATE_TOOLS);
    groups.push(last);

    groups
}

fn weight_paint_groups(facts: ToolModeFacts) -> Vec<Vec<ToolRow>> {
    let mut groups = vec![WEIGHT_PAINT_TOOLS.to_vec(), vec![SAMPLE_WEIGHT_TOOLS]];

    if facts.posing {
        groups.extend(POSED_WEIGHT_TOOLS.iter().map(|rows| rows.to_vec()));
    }

    let mut last = Vec::new();

    if facts.face_mask || facts.vertex_mask || facts.posing {
        last.push(MASKED_SELECT_TOOLS);
    }

    last.push(ANNOTATE_TOOLS);
    groups.push(last);

    groups
}

fn fixed_groups(groups: &[&[ToolRow]]) -> Vec<Vec<ToolRow>> {
    groups.iter().map(|rows| rows.to_vec()).collect()
}

pub fn tool_groups_of(mode: ChromeMode, object_kind: Option<ChromeObjectKind>, facts: ToolModeFacts) -> Vec<ToolGroup> {
    let groups = match (mode, object_kind) {
        (ChromeMode::Sculpt, _) => sculpt_groups(facts),
        (ChromeMode::TexturePaint, _) => painting_groups(TEXTURE_PAINT_TOOLS, facts.face_mask),
        (ChromeMode::VertexPaint, _) => painting_groups(VERTEX_PAINT_TOOLS, facts.face_mask || facts.vertex_mask),
        (ChromeMode::WeightPaint, _) => weight_paint_groups(facts),
        (ChromeMode::Object, _) => fixed_groups(&[DEFAULT_GROUPS, OBJECT_GROUPS].concat()),
        (ChromeMode::Pose, _) => fixed_groups(&[DEFAULT_GROUPS, POSE_GROUPS].concat()),
        (ChromeMode::SculptCurves, _) => fixed_groups(SCULPT_CURVES_GROUPS),
        (ChromeMode::ParticleEdit, _) => {
            let mut groups = fixed_groups(PARTICLE_GROUPS);

            groups.push(PARTICLE_BRUSH_TOOLS.to_vec());

            groups
        }
        (ChromeMode::PaintGreasePencil, _) => fixed_groups(STROKE_PAINT_GROUPS),
        (ChromeMode::SculptGreasePencil, _) => fixed_groups(STROKE_SCULPT_GROUPS),
        (ChromeMode::WeightGreasePencil, _) => fixed_groups(STROKE_WEIGHT_GROUPS),
        (ChromeMode::VertexGreasePencil, _) => fixed_groups(STROKE_VERTEX_GROUPS),
        (ChromeMode::Edit, Some(ChromeObjectKind::Mesh)) => fixed_groups(&[DEFAULT_GROUPS, EDIT_MESH_GROUPS].concat()),
        (ChromeMode::Edit, Some(ChromeObjectKind::Armature)) => {
            fixed_groups(&[DEFAULT_GROUPS, EDIT_ARMATURE_GROUPS].concat())
        }
        (ChromeMode::Edit, Some(ChromeObjectKind::Text)) => fixed_groups(EDIT_TEXT_GROUPS),
        (ChromeMode::Edit, _) => fixed_groups(DEFAULT_GROUPS),
    };

    let mut toolbar: Vec<ToolGroup> = groups.iter().map(|rows| tool_group_of(rows)).collect();

    if (mode, object_kind) == (ChromeMode::Edit, Some(ChromeObjectKind::Curve)) {
        toolbar.extend(EditCurveTools::curve_groups().iter().map(|group| {
            ToolGroup {
                slots: group
                    .iter()
                    .map(|tool| ToolSlot {
                        members: tool
                            .members
                            .iter()
                            .map(|member| ToolEntry {
                                title: member.title.clone(),
                                icon: member.icon.clone(),
                                arrives: member.arrives.clone(),
                                uses_brushes: false,
                            })
                            .collect(),
                    })
                    .collect(),
            }
        }));
    }

    toolbar
}

fn tool_group_of(rows: &[ToolRow]) -> ToolGroup {
    let slots = rows
        .iter()
        .map(|row| ToolSlot {
            members: row
                .iter()
                .map(|definition| ToolEntry {
                    title: definition.title.to_owned(),
                    icon: definition.icon.to_owned(),
                    arrives: definition.arrives.map(str::to_owned),
                    uses_brushes: definition.uses_brushes,
                })
                .collect(),
        })
        .collect();

    ToolGroup { slots }
}
