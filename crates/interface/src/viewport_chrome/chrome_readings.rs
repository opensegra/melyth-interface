use crate::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub fn chrome_mode_of(engine: &EngineSnapshot) -> ChromeMode {
    let project = engine.project();

    if !project.editing().is_empty() {
        ChromeMode::Edit
    } else if !project.weight_painting().is_empty() {
        ChromeMode::WeightPaint
    } else if !project.sculpting().is_empty() {
        ChromeMode::Sculpt
    } else if !project.vertex_painting().is_empty() {
        ChromeMode::VertexPaint
    } else if !project.texture_painting().is_empty() {
        ChromeMode::TexturePaint
    } else if !project.posing().is_empty() {
        ChromeMode::Pose
    } else if !project.curves_sculpting().is_empty() {
        ChromeMode::SculptCurves
    } else if !project.particle_editing().is_empty() {
        ChromeMode::ParticleEdit
    } else if let Some(mode) = project.active_grease_pencil_mode().and_then(ChromeMode::of_grease_pencil_mode) {
        mode
    } else {
        ChromeMode::Object
    }
}

pub fn chrome_object_kind_of(engine: &EngineSnapshot) -> Option<ChromeObjectKind> {
    let project = engine.project();
    let active = project.active_part().and_then(|id| project.parts().by_id(id))?;
    let kind = &active.kind;

    let chrome_kind = if kind.is_mesh() {
        ChromeObjectKind::Mesh
    } else if kind.is_text() {
        ChromeObjectKind::Text
    } else if kind.is_curve() {
        ChromeObjectKind::Curve
    } else if kind.is_metaball() {
        ChromeObjectKind::Metaball
    } else if kind.is_lattice() {
        ChromeObjectKind::Lattice
    } else if kind.is_armature() {
        ChromeObjectKind::Armature
    } else if kind.is_point_cloud() {
        ChromeObjectKind::PointCloud
    } else if kind.is_hair_curves() {
        ChromeObjectKind::HairCurves
    } else {
        ChromeObjectKind::Other
    };

    Some(chrome_kind)
}
