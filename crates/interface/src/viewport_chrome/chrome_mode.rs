use melyth_action_values::rigging::object::kind::ObjectMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChromeMode {
    #[default]
    Object,
    Edit,
    Sculpt,
    VertexPaint,
    WeightPaint,
    TexturePaint,
    Pose,
    SculptCurves,
    ParticleEdit,
    SculptGreasePencil,
    PaintGreasePencil,
    WeightGreasePencil,
    VertexGreasePencil,
}

impl ChromeMode {
    pub const ALL: [Self; 13] = [
        Self::Object,
        Self::Edit,
        Self::Sculpt,
        Self::VertexPaint,
        Self::WeightPaint,
        Self::TexturePaint,
        Self::Pose,
        Self::SculptCurves,
        Self::ParticleEdit,
        Self::SculptGreasePencil,
        Self::PaintGreasePencil,
        Self::WeightGreasePencil,
        Self::VertexGreasePencil,
    ];

    pub const GREASE_PENCIL_MODES: [Self; 4] =
        [Self::SculptGreasePencil, Self::PaintGreasePencil, Self::WeightGreasePencil, Self::VertexGreasePencil];

    pub fn identifier(self) -> &'static str {
        match self {
            Self::Object => "OBJECT",
            Self::Edit => "EDIT",
            Self::Sculpt => "SCULPT",
            Self::VertexPaint => "VERTEX_PAINT",
            Self::WeightPaint => "WEIGHT_PAINT",
            Self::TexturePaint => "TEXTURE_PAINT",
            Self::Pose => "POSE",
            Self::SculptCurves => "SCULPT_CURVES",
            Self::ParticleEdit => "PARTICLE_EDIT",
            Self::SculptGreasePencil => "SCULPT_GREASE_PENCIL",
            Self::PaintGreasePencil => "PAINT_GREASE_PENCIL",
            Self::WeightGreasePencil => "WEIGHT_GREASE_PENCIL",
            Self::VertexGreasePencil => "VERTEX_GREASE_PENCIL",
        }
    }

    pub fn tool_panels_tab(self) -> Option<&'static str> {
        match self {
            Self::Object => Some("tool.object"),
            Self::Edit => Some("tool.edit"),
            Self::Sculpt => Some("tool.sculpt"),
            Self::VertexPaint => Some("tool.vertex_paint"),
            Self::WeightPaint => Some("tool.weight_paint"),
            Self::TexturePaint => Some("tool.texture_paint"),
            Self::Pose => Some("tool.pose"),
            Self::SculptGreasePencil => Some("tool.grease_pencil_sculpt"),
            Self::PaintGreasePencil => Some("tool.grease_pencil_paint"),
            Self::WeightGreasePencil => Some("tool.grease_pencil_weight_paint"),
            Self::VertexGreasePencil => Some("tool.grease_pencil_vertex_paint"),
            Self::SculptCurves | Self::ParticleEdit => None,
        }
    }

    pub fn tool_record_mode(self, object: Option<ChromeObjectKind>) -> Option<&'static str> {
        let mode = match self {
            Self::Object => "OBJECT",
            Self::Sculpt => "SCULPT",
            Self::VertexPaint => "PAINT_VERTEX",
            Self::WeightPaint => "PAINT_WEIGHT",
            Self::TexturePaint => "PAINT_TEXTURE",
            Self::Pose => "POSE",
            Self::SculptCurves => "SCULPT_CURVES",
            Self::ParticleEdit => "PARTICLE",
            Self::SculptGreasePencil => "SCULPT_GREASE_PENCIL",
            Self::PaintGreasePencil => "PAINT_GREASE_PENCIL",
            Self::WeightGreasePencil => "WEIGHT_GREASE_PENCIL",
            Self::VertexGreasePencil => "VERTEX_GREASE_PENCIL",
            Self::Edit => match object? {
                ChromeObjectKind::Mesh => "EDIT_MESH",
                ChromeObjectKind::Curve => "EDIT_CURVE",
                ChromeObjectKind::Surface => "EDIT_SURFACE",
                ChromeObjectKind::Text => "EDIT_TEXT",
                ChromeObjectKind::Metaball => "EDIT_METABALL",
                ChromeObjectKind::Lattice => "EDIT_LATTICE",
                ChromeObjectKind::Armature => "EDIT_ARMATURE",
                ChromeObjectKind::PointCloud => "EDIT_POINTCLOUD",
                ChromeObjectKind::HairCurves => "EDIT_CURVES",
                ChromeObjectKind::Other => return None,
            },
        };

        Some(mode)
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Object => "Object Mode",
            Self::Edit => "Edit Mode",
            Self::Sculpt => "Sculpt Mode",
            Self::VertexPaint => "Vertex Paint",
            Self::WeightPaint => "Weight Paint",
            Self::TexturePaint => "Texture Paint",
            Self::Pose => "Pose Mode",
            Self::SculptCurves => "Sculpt Mode",
            Self::ParticleEdit => "Particle Edit",
            Self::SculptGreasePencil => "Sculpt Mode",
            Self::PaintGreasePencil => "Draw Mode",
            Self::WeightGreasePencil => "Weight Paint",
            Self::VertexGreasePencil => "Vertex Paint",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Object => "OBJECT_DATAMODE",
            Self::Edit => "EDITMODE_HLT",
            Self::Sculpt => "SCULPTMODE_HLT",
            Self::VertexPaint => "VPAINT_HLT",
            Self::WeightPaint => "WPAINT_HLT",
            Self::TexturePaint => "TPAINT_HLT",
            Self::Pose => "POSE_HLT",
            Self::SculptCurves => "SCULPTMODE_HLT",
            Self::ParticleEdit => "PARTICLEMODE",
            Self::SculptGreasePencil => "SCULPTMODE_HLT",
            Self::PaintGreasePencil => "GREASEPENCIL",
            Self::WeightGreasePencil => "WPAINT_HLT",
            Self::VertexGreasePencil => "VPAINT_HLT",
        }
    }

    pub fn paints_mesh(self) -> bool {
        matches!(self, Self::Sculpt | Self::VertexPaint | Self::WeightPaint | Self::TexturePaint)
    }

    pub fn of_grease_pencil_mode(mode: ObjectMode) -> Option<Self> {
        match mode {
            ObjectMode::SculptGreasePencil => Some(Self::SculptGreasePencil),
            ObjectMode::PaintGreasePencil => Some(Self::PaintGreasePencil),
            ObjectMode::WeightGreasePencil => Some(Self::WeightGreasePencil),
            ObjectMode::VertexGreasePencil => Some(Self::VertexGreasePencil),
            ObjectMode::Object
            | ObjectMode::Edit
            | ObjectMode::Sculpt
            | ObjectMode::VertexPaint
            | ObjectMode::WeightPaint
            | ObjectMode::TexturePaint
            | ObjectMode::Pose
            | ObjectMode::SculptCurves => None,
        }
    }

    pub fn grease_pencil_object_mode(self) -> Option<ObjectMode> {
        match self {
            Self::SculptGreasePencil => Some(ObjectMode::SculptGreasePencil),
            Self::PaintGreasePencil => Some(ObjectMode::PaintGreasePencil),
            Self::WeightGreasePencil => Some(ObjectMode::WeightGreasePencil),
            Self::VertexGreasePencil => Some(ObjectMode::VertexGreasePencil),
            Self::Object
            | Self::Edit
            | Self::Sculpt
            | Self::VertexPaint
            | Self::WeightPaint
            | Self::TexturePaint
            | Self::Pose
            | Self::SculptCurves
            | Self::ParticleEdit => None,
        }
    }

    pub fn from_identifier(identifier: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.identifier() == identifier)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChromeObjectKind {
    Mesh,
    Curve,
    Surface,
    Text,
    Metaball,
    Lattice,
    Armature,
    PointCloud,
    HairCurves,
    Other,
}

impl ChromeObjectKind {
    pub fn available_modes(kind: Option<Self>) -> Vec<ChromeMode> {
        match kind {
            Some(Self::Mesh) => vec![
                ChromeMode::Object,
                ChromeMode::Edit,
                ChromeMode::Sculpt,
                ChromeMode::VertexPaint,
                ChromeMode::WeightPaint,
                ChromeMode::TexturePaint,
            ],
            Some(Self::Armature) => vec![ChromeMode::Object, ChromeMode::Edit, ChromeMode::Pose],
            Some(Self::HairCurves) => vec![ChromeMode::Object, ChromeMode::Edit, ChromeMode::SculptCurves],
            Some(Self::Curve | Self::Surface | Self::Text | Self::Metaball | Self::Lattice | Self::PointCloud) => {
                vec![ChromeMode::Object, ChromeMode::Edit]
            }
            Some(Self::Other) | None => vec![ChromeMode::Object],
        }
    }

    pub fn edit_menu_suffix(self) -> &'static str {
        match self {
            Self::Mesh => "mesh",
            Self::Curve => "curve",
            Self::Surface => "surface",
            Self::Text => "text",
            Self::Metaball => "metaball",
            Self::Lattice => "lattice",
            Self::Armature => "armature",
            Self::PointCloud => "pointcloud",
            Self::HairCurves => "curves",
            Self::Other => "object",
        }
    }

    pub fn edit_menu_title(self) -> &'static str {
        match self {
            Self::Mesh => "Mesh",
            Self::Curve => "Curve",
            Self::Surface => "Surface",
            Self::Text => "Text",
            Self::Metaball => "Metaball",
            Self::Lattice => "Lattice",
            Self::Armature => "Armature",
            Self::PointCloud => "Point Cloud",
            Self::HairCurves => "Curves",
            Self::Other => "Object",
        }
    }
}

pub const MESH_SELECT_MODE_PATH_PREFIX: &str = "tool.mesh_select_mode.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeshSelectKind {
    Vertex,
    Edge,
    Face,
}

impl MeshSelectKind {
    pub const ALL: [Self; 3] = [Self::Vertex, Self::Edge, Self::Face];

    pub fn identifier(self) -> &'static str {
        match self {
            Self::Vertex => "vertex",
            Self::Edge => "edge",
            Self::Face => "face",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Vertex => "VERTEXSEL",
            Self::Edge => "EDGESEL",
            Self::Face => "FACESEL",
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::Vertex => "Vertex select - Shift-Click for multiple modes, Ctrl-Click contracts selection",
            Self::Edge => {
                "Edge select - Shift-Click for multiple modes, Ctrl-Click expands/contracts selection depending on the current mode"
            }
            Self::Face => "Face select - Shift-Click for multiple modes, Ctrl-Click expands selection",
        }
    }

    pub fn shown_path(self) -> String {
        format!("{MESH_SELECT_MODE_PATH_PREFIX}{}", self.identifier())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewport_chrome::melyth_viewport_chrome_snapshot::mode_toggle_action;
    use melyth_actions::operator_ids::Action;
    use melyth_actions::actions_physics::curves_sculpt_action::CurvesSculptAction;

    #[test]
    fn hair_curves_offer_sculpt_curves_and_other_curve_kinds_do_not() {
        let hair = ChromeObjectKind::available_modes(Some(ChromeObjectKind::HairCurves));
        let curve = ChromeObjectKind::available_modes(Some(ChromeObjectKind::Curve));

        assert_eq!(hair, vec![ChromeMode::Object, ChromeMode::Edit, ChromeMode::SculptCurves]);
        assert!(!curve.contains(&ChromeMode::SculptCurves));
    }

    #[test]
    fn sculpt_curves_round_trips_through_its_identifier() {
        assert_eq!(ChromeMode::SculptCurves.identifier(), "SCULPT_CURVES");
        assert_eq!(ChromeMode::from_identifier("SCULPT_CURVES"), Some(ChromeMode::SculptCurves));
        assert_eq!(ChromeMode::SculptCurves.tool_record_mode(None), Some("SCULPT_CURVES"));
    }

    #[test]
    fn sculpt_curves_toggles_through_the_curves_sculpt_action() {
        assert!(matches!(
            mode_toggle_action(ChromeMode::SculptCurves),
            Some(Action::CurvesSculpt(CurvesSculptAction::SculptmodeToggle))
        ));
    }
}
