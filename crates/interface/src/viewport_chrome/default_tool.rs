use crate::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use crate::viewport_chrome::tool_slots::ToolGroup;

pub const SELECT_BOX_TITLE: &str = "Select Box";
pub const SELECT_TEXT_TITLE: &str = "Select Text";
pub const BRUSH_TITLE: &str = "Brush";
pub const PARTICLE_DEFAULT_TITLE: &str = "Comb";
pub const EDIT_TEXT_CONTEXT: &str = "EDIT_TEXT";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DefaultToolContext {
    pub mode: ChromeMode,
    pub object_kind: Option<ChromeObjectKind>,
}

impl DefaultToolContext {
    pub fn identifier(self) -> &'static str {
        match self.mode {
            ChromeMode::Object => "OBJECT",
            ChromeMode::Pose => "POSE",
            ChromeMode::SculptCurves => "SCULPT_CURVES",
            ChromeMode::Sculpt => "SCULPT",
            ChromeMode::VertexPaint => "PAINT_VERTEX",
            ChromeMode::WeightPaint => "PAINT_WEIGHT",
            ChromeMode::TexturePaint => "PAINT_TEXTURE",
            ChromeMode::ParticleEdit => "PARTICLE",
            ChromeMode::SculptGreasePencil => "SCULPT_GREASE_PENCIL",
            ChromeMode::PaintGreasePencil => "PAINT_GREASE_PENCIL",
            ChromeMode::WeightGreasePencil => "WEIGHT_GREASE_PENCIL",
            ChromeMode::VertexGreasePencil => "VERTEX_GREASE_PENCIL",
            ChromeMode::Edit => match self.object_kind {
                Some(ChromeObjectKind::Mesh) | None => "EDIT_MESH",
                Some(ChromeObjectKind::Curve) => "EDIT_CURVE",
                Some(ChromeObjectKind::Surface) => "EDIT_SURFACE",
                Some(ChromeObjectKind::Text) => EDIT_TEXT_CONTEXT,
                Some(ChromeObjectKind::Metaball) => "EDIT_METABALL",
                Some(ChromeObjectKind::Lattice) => "EDIT_LATTICE",
                Some(ChromeObjectKind::Armature) => "EDIT_ARMATURE",
                Some(ChromeObjectKind::PointCloud) => "EDIT_POINTCLOUD",
                Some(ChromeObjectKind::HairCurves) => "EDIT_CURVES",
                Some(ChromeObjectKind::Other) => "EDIT",
            },
        }
    }

    pub fn default_tool_title(self) -> &'static str {
        match self.identifier() {
            EDIT_TEXT_CONTEXT => SELECT_TEXT_TITLE,
            _ => default_tool_title(self.mode),
        }
    }
}

pub fn default_tool_title(mode: ChromeMode) -> &'static str {
    match mode {
        ChromeMode::Sculpt
        | ChromeMode::VertexPaint
        | ChromeMode::WeightPaint
        | ChromeMode::TexturePaint
        | ChromeMode::SculptCurves
        | ChromeMode::SculptGreasePencil
        | ChromeMode::PaintGreasePencil
        | ChromeMode::WeightGreasePencil
        | ChromeMode::VertexGreasePencil => BRUSH_TITLE,
        ChromeMode::ParticleEdit => PARTICLE_DEFAULT_TITLE,
        ChromeMode::Object | ChromeMode::Edit | ChromeMode::Pose => SELECT_BOX_TITLE,
    }
}

pub fn shown_tool_title<'title>(
    mode: ChromeMode,
    active_tool: Option<&'title str>,
    groups: &[ToolGroup],
) -> Option<&'title str> {
    shown_tool_title_in(DefaultToolContext { mode, object_kind: None }, active_tool, groups)
}

pub fn shown_tool_title_in<'title>(
    context: DefaultToolContext,
    active_tool: Option<&'title str>,
    groups: &[ToolGroup],
) -> Option<&'title str> {
    let listed = |title: &str| {
        groups.iter().flat_map(|group| group.slots.iter()).any(|slot| slot.member_titled(title).is_some())
    };

    if let Some(active_tool) = active_tool.filter(|title| listed(title)) {
        return Some(active_tool);
    }

    let fallback = context.default_tool_title();

    listed(fallback).then_some(fallback)
}
