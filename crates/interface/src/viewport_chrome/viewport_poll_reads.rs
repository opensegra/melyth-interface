use melyth_action_values::engine::render_engine::RenderEngine;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_panels_snapshot::object_path;

pub const VIEWPORT_DEBUG_READ: &str = "PreferencesExperimental.use_viewport_debug";
pub const PAINT_MASK_VERTEX_FIELD: &str = "data.use_paint_mask_vertex";

const SHADING_TYPE_PATH: &str = "view.shading.type";
const VIEWPORT_AREA: &str = "VIEW_3D";
const GREASE_PENCIL_TYPE: &str = "GREASEPENCIL";
const EDIT_MODE_PREFIX: &str = "EDIT_";

const ACTIVE_OBJECT_READS: [&str; 3] = ["context.active_base", "context.active_object", "context.object"];
const UNSHOWN_BONE_READS: [&str; 4] = ["context.active_pose_bone", "PoseBone.keys", "context.active_bone", "Bone.keys"];
const ABSENT_EXPERIMENTS: [&str; 2] =
    ["PreferencesExperimental.use_cycles_debug", "PreferencesExperimental.use_sculpt_texture_paint"];
const ALWAYS_PRESENT: [&str; 6] = [
    "context.workspace",
    "context.asset_shelf",
    "ToolSettings.particle_edit",
    "ToolSettings.weight_paint",
    "ParticleEdit.brush",
    "context.space_data",
];

fn object_type_of(kind: ChromeObjectKind, mode: ChromeMode) -> Option<&'static str> {
    match kind {
        ChromeObjectKind::Mesh => Some("MESH"),
        ChromeObjectKind::Curve => Some("CURVE"),
        ChromeObjectKind::Surface => Some("SURFACE"),
        ChromeObjectKind::Text => Some("FONT"),
        ChromeObjectKind::Metaball => Some("META"),
        ChromeObjectKind::Lattice => Some("LATTICE"),
        ChromeObjectKind::Armature => Some("ARMATURE"),
        ChromeObjectKind::PointCloud => Some("POINTCLOUD"),
        ChromeObjectKind::HairCurves => Some("CURVES"),
        ChromeObjectKind::Other if mode == ChromeMode::Edit => Some(GREASE_PENCIL_TYPE),
        ChromeObjectKind::Other => mode.grease_pencil_object_mode().map(|_| GREASE_PENCIL_TYPE),
    }
}

fn edit_context_mode_of(object_type: Option<&str>) -> String {
    let edited = match object_type {
        Some("FONT") => "TEXT",
        Some("META") => "METABALL",
        Some(GREASE_PENCIL_TYPE) => "GREASE_PENCIL",
        Some(other) => other,
        None => "MESH",
    };

    format!("{EDIT_MODE_PREFIX}{edited}")
}

pub fn context_mode_of(mode: ChromeMode, object_type: Option<&str>) -> String {
    let fixed = match mode {
        ChromeMode::Edit => return edit_context_mode_of(object_type),
        ChromeMode::Object => "OBJECT",
        ChromeMode::Sculpt => "SCULPT",
        ChromeMode::VertexPaint => "PAINT_VERTEX",
        ChromeMode::WeightPaint => "PAINT_WEIGHT",
        ChromeMode::TexturePaint => "PAINT_TEXTURE",
        ChromeMode::Pose => "POSE",
        ChromeMode::SculptCurves => "SCULPT_CURVES",
        ChromeMode::ParticleEdit => "PARTICLE",
        ChromeMode::SculptGreasePencil => "SCULPT_GREASE_PENCIL",
        ChromeMode::PaintGreasePencil => "PAINT_GREASE_PENCIL",
        ChromeMode::WeightGreasePencil => "WEIGHT_GREASE_PENCIL",
        ChromeMode::VertexGreasePencil => "VERTEX_GREASE_PENCIL",
    };

    fixed.to_owned()
}

fn choice(text: &str) -> ShownValue {
    ShownValue::Choice(text.to_owned())
}

pub fn viewport_poll_reads(
    snapshot: &ViewportChromeSnapshot,
    render_engine: RenderEngine,
) -> Vec<(&'static str, ShownValue)> {
    let panels = &snapshot.panels;
    let mode = snapshot.mode;
    let active = panels.active_object.as_ref();
    let object_type = active.and(snapshot.object_kind).and_then(|kind| object_type_of(kind, mode));
    let object_read = |shown: ShownValue| if active.is_some() { shown } else { ShownValue::Missing };
    let paint_mask = active
        .and_then(|object| panels.values.get(&object_path(&object.name, PAINT_MASK_VERTEX_FIELD)))
        .cloned()
        .unwrap_or(ShownValue::Missing);
    let weights = panels.vertex_weights.as_ref().map_or(0, |weights| weights.rows.len());
    let paints = mode.paints_mesh() || mode == ChromeMode::Sculpt || mode.grease_pencil_object_mode().is_some();

    let mut reads: Vec<(&'static str, ShownValue)> = vec![
        ("Object.type", object_type.map_or(ShownValue::Missing, choice)),
        ("Object.mode", object_read(choice(mode.identifier()))),
        ("Object.keys", object_read(ShownValue::Flag(!panels.sidebar.custom_properties.is_empty()))),
        ("Mesh.active_vertex_weights", object_read(ShownValue::Whole(weights as i64))),
        ("Mesh.use_paint_mask_vertex", paint_mask),
        ("context.mode", choice(&context_mode_of(mode, object_type))),
        ("context.weight_paint_object", ShownValue::Flag(mode == ChromeMode::WeightPaint)),
        ("context.vertex_paint_object", ShownValue::Flag(mode == ChromeMode::VertexPaint)),
        ("context.particle_edit_object", ShownValue::Flag(mode == ChromeMode::ParticleEdit)),
        ("context.shape_tool", ShownValue::Flag(snapshot.active_tool_draws_stroke_shape())),
        ("Paint.brush", ShownValue::Flag(paints)),
        ("Area.type", choice(VIEWPORT_AREA)),
        ("Space.type", choice(VIEWPORT_AREA)),
        ("SpaceView3D.region_quadviews", ShownValue::Flag(panels.guides.quad.is_some())),
        ("View3DShading.type", panels.value(SHADING_TYPE_PATH).clone()),
        ("render.engine", choice(render_engine.identifier())),
        (VIEWPORT_DEBUG_READ, ShownValue::Flag(panels.flag(VIEWPORT_DEBUG_READ))),
    ];

    reads.extend(ACTIVE_OBJECT_READS.map(|read| (read, ShownValue::Flag(active.is_some()))));
    reads.extend(UNSHOWN_BONE_READS.map(|read| (read, ShownValue::Missing)));
    reads.extend(ABSENT_EXPERIMENTS.map(|read| (read, ShownValue::Flag(false))));
    reads.extend(ALWAYS_PRESENT.map(|read| (read, ShownValue::Flag(true))));

    reads
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewport_chrome::viewport_panels_snapshot::ViewportActiveObject;

    fn read<'reads>(reads: &'reads [(&'static str, ShownValue)], path: &str) -> Option<&'reads ShownValue> {
        reads.iter().find(|(listed, _)| *listed == path).map(|(_, shown)| shown)
    }

    #[test]
    fn only_the_shape_tools_of_draw_mode_read_as_shape_tools() {
        let mut snapshot =
            ViewportChromeSnapshot::of_mode(ChromeMode::PaintGreasePencil, Some(ChromeObjectKind::Other));
        let shape_read = |snapshot: &ViewportChromeSnapshot| {
            read(&viewport_poll_reads(snapshot, RenderEngine::RealTime), "context.shape_tool").cloned()
        };

        snapshot.active_tool = Some("Arc".to_owned());
        assert_eq!(shape_read(&snapshot), Some(ShownValue::Flag(true)));

        snapshot.active_tool = Some("Brush".to_owned());
        assert_eq!(shape_read(&snapshot), Some(ShownValue::Flag(false)));
    }

    #[test]
    fn viewport_debug_reads_as_the_preference_the_view_supplies() {
        let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Object, None);
        let debug_read = |snapshot: &ViewportChromeSnapshot| {
            read(&viewport_poll_reads(snapshot, RenderEngine::RealTime), VIEWPORT_DEBUG_READ).cloned()
        };

        assert_eq!(debug_read(&snapshot), Some(ShownValue::Flag(false)));

        snapshot.panels.values.insert(VIEWPORT_DEBUG_READ.to_owned(), ShownValue::Flag(true));
        assert_eq!(debug_read(&snapshot), Some(ShownValue::Flag(true)));
    }

    #[test]
    fn the_viewport_supplies_its_object_and_mode_reads_from_the_chrome_facts() {
        let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Edit, Some(ChromeObjectKind::Armature));

        snapshot.panels.active_object = Some(ViewportActiveObject { name: "Rig".to_owned(), locked: false });

        let reads = viewport_poll_reads(&snapshot, RenderEngine::PathTracer);

        assert_eq!(read(&reads, "Object.type"), Some(&choice("ARMATURE")));
        assert_eq!(read(&reads, "Object.mode"), Some(&choice("EDIT")));
        assert_eq!(read(&reads, "context.mode"), Some(&choice("EDIT_ARMATURE")));
        assert_eq!(read(&reads, "context.active_base"), Some(&ShownValue::Flag(true)));
        assert_eq!(read(&reads, "render.engine"), Some(&choice("CYCLES")));
        assert_eq!(read(&reads, "Mesh.use_paint_mask_vertex"), Some(&ShownValue::Missing));

        assert_eq!(object_type_of(ChromeObjectKind::Other, ChromeMode::Edit), Some(GREASE_PENCIL_TYPE));
        assert_eq!(object_type_of(ChromeObjectKind::Other, ChromeMode::Object), None);

        let empty = ViewportChromeSnapshot::of_mode(ChromeMode::Object, None);
        let reads = viewport_poll_reads(&empty, RenderEngine::RealTime);

        assert_eq!(read(&reads, "context.active_object"), Some(&ShownValue::Flag(false)));
        assert_eq!(read(&reads, "Object.type"), Some(&ShownValue::Missing));
        assert_eq!(read(&reads, "Object.mode"), Some(&ShownValue::Missing));
        assert_eq!(read(&reads, "context.shape_tool"), Some(&ShownValue::Flag(false)));
        assert_eq!(context_mode_of(ChromeMode::WeightPaint, Some("MESH")), "PAINT_WEIGHT");
        assert_eq!(context_mode_of(ChromeMode::Edit, Some("FONT")), "EDIT_TEXT");
    }
}
