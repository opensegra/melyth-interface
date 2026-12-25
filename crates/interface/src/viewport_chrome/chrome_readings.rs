use crate::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use melyth_action_values::rigging::object::kind::{ObjectMode, ObjectType};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub fn chrome_mode_of(engine: &EngineSnapshot) -> ChromeMode {
    let facts = engine.mode_facts();

    match facts.mode {
        ObjectMode::Edit => ChromeMode::Edit,
        ObjectMode::WeightPaint => ChromeMode::WeightPaint,
        ObjectMode::Sculpt => ChromeMode::Sculpt,
        ObjectMode::VertexPaint => ChromeMode::VertexPaint,
        ObjectMode::TexturePaint => ChromeMode::TexturePaint,
        ObjectMode::Pose => ChromeMode::Pose,
        ObjectMode::SculptCurves => ChromeMode::SculptCurves,
        ObjectMode::Object
        | ObjectMode::SculptGreasePencil
        | ObjectMode::PaintGreasePencil
        | ObjectMode::WeightGreasePencil
        | ObjectMode::VertexGreasePencil => {
            if facts.edits_particles {
                return ChromeMode::ParticleEdit;
            }

            facts.grease_pencil_mode.and_then(ChromeMode::of_grease_pencil_mode).unwrap_or(ChromeMode::Object)
        }
    }
}

pub fn chrome_object_kind_of(engine: &EngineSnapshot) -> Option<ChromeObjectKind> {
    let chrome_kind = match engine.active_object_type()? {
        ObjectType::Mesh => ChromeObjectKind::Mesh,
        ObjectType::Text => ChromeObjectKind::Text,
        ObjectType::Curve => ChromeObjectKind::Curve,
        ObjectType::Metaball => ChromeObjectKind::Metaball,
        ObjectType::Lattice => ChromeObjectKind::Lattice,
        ObjectType::Armature => ChromeObjectKind::Armature,
        ObjectType::PointCloud => ChromeObjectKind::PointCloud,
        ObjectType::HairCurves => ChromeObjectKind::HairCurves,
        ObjectType::Empty
        | ObjectType::Light
        | ObjectType::Camera
        | ObjectType::Surface
        | ObjectType::Volume
        | ObjectType::LightProbe
        | ObjectType::GreasePencil
        | ObjectType::Speaker => ChromeObjectKind::Other,
    };

    Some(chrome_kind)
}
