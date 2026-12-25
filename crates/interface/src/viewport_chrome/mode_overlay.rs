use crate::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModeOverlay {
    EditMesh,
    EditCurve,
    EditCurves,
    Sculpt,
    WeightPaint,
    VertexPaint,
    TexturePaint,
}

impl ModeOverlay {
    pub const ALL: [Self; 7] = [
        Self::EditMesh,
        Self::EditCurve,
        Self::EditCurves,
        Self::Sculpt,
        Self::WeightPaint,
        Self::VertexPaint,
        Self::TexturePaint,
    ];

    pub fn of_mode(mode: ChromeMode, object_kind: Option<ChromeObjectKind>) -> Option<Self> {
        match (mode, object_kind) {
            (ChromeMode::Edit, Some(ChromeObjectKind::Mesh)) => Some(Self::EditMesh),
            (ChromeMode::Edit, Some(ChromeObjectKind::Curve)) => Some(Self::EditCurve),
            (ChromeMode::Edit, Some(ChromeObjectKind::HairCurves)) => Some(Self::EditCurves),
            (ChromeMode::Sculpt, _) => Some(Self::Sculpt),
            (ChromeMode::WeightPaint, _) => Some(Self::WeightPaint),
            (ChromeMode::VertexPaint, _) => Some(Self::VertexPaint),
            (ChromeMode::TexturePaint, _) => Some(Self::TexturePaint),
            _ => None,
        }
    }

    pub fn popup_id(self) -> &'static str {
        match self {
            Self::EditMesh => "VIEW3D_PT_overlay_edit_mesh",
            Self::EditCurve => "VIEW3D_PT_overlay_edit_curve",
            Self::EditCurves => "VIEW3D_PT_overlay_edit_curves",
            Self::Sculpt => "VIEW3D_PT_overlay_sculpt",
            Self::WeightPaint => "VIEW3D_PT_overlay_weight_paint",
            Self::VertexPaint => "VIEW3D_PT_overlay_vertex_paint",
            Self::TexturePaint => "VIEW3D_PT_overlay_texture_paint",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::EditMesh => "Mesh Edit Mode",
            Self::EditCurve => "Curve Edit Mode",
            Self::EditCurves => "Curves Edit Mode",
            Self::Sculpt => "Sculpt",
            Self::WeightPaint => "Weight Paint",
            Self::VertexPaint => "Vertex Paint",
            Self::TexturePaint => "Texture Paint",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::EditMesh | Self::EditCurve | Self::EditCurves => "EDITMODE_HLT",
            Self::Sculpt => "SCULPTMODE_HLT",
            Self::WeightPaint => "WPAINT_HLT",
            Self::VertexPaint => "VPAINT_HLT",
            Self::TexturePaint => "TPAINT_HLT",
        }
    }
}
