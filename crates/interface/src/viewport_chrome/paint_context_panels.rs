use crate::viewport_chrome::table_popup::TablePopup;
use melyth_action_values::sculpt_paint::modes::PaintMode;

pub const SCULPT_CONTEXT: TablePopup = TablePopup { panel_id: "VIEW3D_PT_sculpt_context_menu", title: "Sculpt" };

pub const VERTEX_PAINT_CONTEXT: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_paint_vertex_context_menu", title: "Vertex Paint" };

pub const WEIGHT_PAINT_CONTEXT: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_paint_weight_context_menu", title: "Weights" };

pub const TEXTURE_PAINT_CONTEXT: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_paint_texture_context_menu", title: "Texture Paint" };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaintContextPanel {
    pub popup: TablePopup,
    pub tab: &'static str,
}

pub fn paint_context_panel_of(mode: PaintMode) -> PaintContextPanel {
    match mode {
        PaintMode::Sculpt => PaintContextPanel { popup: SCULPT_CONTEXT, tab: "context.sculpt" },
        PaintMode::VertexPaint => PaintContextPanel { popup: VERTEX_PAINT_CONTEXT, tab: "context.vertex_paint" },
        PaintMode::WeightPaint => PaintContextPanel { popup: WEIGHT_PAINT_CONTEXT, tab: "context.weight_paint" },
        PaintMode::TexturePaint => PaintContextPanel { popup: TEXTURE_PAINT_CONTEXT, tab: "context.texture_paint" },
    }
}
