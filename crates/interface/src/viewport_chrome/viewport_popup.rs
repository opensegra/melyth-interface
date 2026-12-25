use crate::panels::panel_row::RegionLayout;
use crate::viewport_chrome::last_operation_layout::{last_operation_layout, last_operation_values};
use crate::viewport_chrome::popover_shading::shading_layout;
use crate::viewport_chrome::popover_transform::pivot_layout;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_popup_kind::ViewportPopup;
use crate::viewport_chrome::viewport_popup_kind::{
    BRUSH_CURSOR, BRUSH_FALLOFF, BRUSH_SETTINGS, BRUSH_STROKE, BRUSH_TEXTURE, BRUSH_TEXTURE_MASK, IMAGE_PAINT_OPTIONS,
    SCULPT_DYNTOPO, SCULPT_OPTIONS, SCULPT_REMESH, SCULPT_SYMMETRY, STROKE_ADVANCED, STROKE_FILL_ADVANCED,
    STROKE_SCULPT_BRUSH, STROKE_SETTINGS, STROKE_WEIGHT_OPTIONS, VERTEX_PAINT_OPTIONS, VERTEX_PAINT_SYMMETRY,
    WEIGHT_PAINT_OPTIONS, WEIGHT_PAINT_SYMMETRY,
};

use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::table_popup::TablePopup;

pub fn brush_popups_of(mode: ChromeMode) -> Vec<TablePopup> {
    let mut popups = vec![BRUSH_SETTINGS];

    if mode != ChromeMode::WeightPaint {
        popups.push(BRUSH_TEXTURE);
    }
    if mode == ChromeMode::TexturePaint {
        popups.push(BRUSH_TEXTURE_MASK);
    }

    popups.extend([BRUSH_STROKE, BRUSH_FALLOFF, BRUSH_CURSOR]);

    popups
}

pub fn mode_popups_of(mode: ChromeMode) -> Vec<TablePopup> {
    match mode {
        ChromeMode::Sculpt => vec![SCULPT_DYNTOPO, SCULPT_REMESH, SCULPT_OPTIONS],
        ChromeMode::VertexPaint => vec![VERTEX_PAINT_OPTIONS],
        ChromeMode::WeightPaint => vec![WEIGHT_PAINT_OPTIONS],
        ChromeMode::TexturePaint => vec![IMAGE_PAINT_OPTIONS],
        ChromeMode::Object
        | ChromeMode::Edit
        | ChromeMode::Pose
        | ChromeMode::SculptCurves
        | ChromeMode::ParticleEdit
        | ChromeMode::SculptGreasePencil
        | ChromeMode::PaintGreasePencil
        | ChromeMode::WeightGreasePencil
        | ChromeMode::VertexGreasePencil => Vec::new(),
    }
}

pub fn symmetry_popup_of(mode: ChromeMode) -> Option<TablePopup> {
    match mode {
        ChromeMode::Sculpt => Some(SCULPT_SYMMETRY),
        ChromeMode::VertexPaint => Some(VERTEX_PAINT_SYMMETRY),
        ChromeMode::WeightPaint => Some(WEIGHT_PAINT_SYMMETRY),
        ChromeMode::Object
        | ChromeMode::Edit
        | ChromeMode::Pose
        | ChromeMode::TexturePaint
        | ChromeMode::SculptCurves
        | ChromeMode::ParticleEdit
        | ChromeMode::SculptGreasePencil
        | ChromeMode::PaintGreasePencil
        | ChromeMode::WeightGreasePencil
        | ChromeMode::VertexGreasePencil => None,
    }
}

pub fn stroke_popups_of(mode: ChromeMode) -> Vec<TablePopup> {
    match mode {
        ChromeMode::PaintGreasePencil => vec![STROKE_ADVANCED, STROKE_FILL_ADVANCED, STROKE_SETTINGS],
        ChromeMode::SculptGreasePencil => vec![STROKE_SCULPT_BRUSH],
        ChromeMode::WeightGreasePencil => vec![STROKE_WEIGHT_OPTIONS],
        ChromeMode::Object
        | ChromeMode::Edit
        | ChromeMode::Sculpt
        | ChromeMode::VertexPaint
        | ChromeMode::WeightPaint
        | ChromeMode::TexturePaint
        | ChromeMode::Pose
        | ChromeMode::SculptCurves
        | ChromeMode::ParticleEdit
        | ChromeMode::VertexGreasePencil => Vec::new(),
    }
}

pub fn table_popups_of(mode: ChromeMode) -> Vec<TablePopup> {
    if !mode.paints_mesh() {
        return stroke_popups_of(mode);
    }

    brush_popups_of(mode).into_iter().chain(symmetry_popup_of(mode)).chain(mode_popups_of(mode)).collect()
}

impl ViewportPopup {
    pub fn layout_of(self, snapshot: &ViewportChromeSnapshot) -> RegionLayout {
        match self {
            Self::PivotPoint => pivot_layout(snapshot),
            Self::Shading => shading_layout(
                snapshot.panels.table_layouts.get(self.popup_id()).cloned().unwrap_or_default(),
                snapshot,
            ),
            Self::Overlays
            | Self::Proportional
            | Self::Snapping
            | Self::TransformOrientations
            | Self::Gizmos
            | Self::SculptSnapping
            | Self::SculptAutomasking
            | Self::ObjectTypes
            | Self::ToolOptions => snapshot.panels.table_layouts.get(self.popup_id()).cloned().unwrap_or_default(),
            Self::LastOperation => {
                last_operation_layout(snapshot, &last_operation_values(snapshot)).unwrap_or_default()
            }
            Self::Table(table) => snapshot.panels.table_layouts.get(table.panel_id).cloned().unwrap_or_default(),
            Self::ModeOverlays(_) => snapshot.panels.table_layouts.get(self.popup_id()).cloned().unwrap_or_default(),
        }
    }
}
