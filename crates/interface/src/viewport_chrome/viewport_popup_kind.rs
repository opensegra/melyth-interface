use crate::viewport_chrome::last_operation_layout::LAST_OPERATION_PANEL_ID;
use crate::viewport_chrome::mode_overlay::ModeOverlay;
use crate::viewport_chrome::paint_context_panels::{
    SCULPT_CONTEXT, TEXTURE_PAINT_CONTEXT, VERTEX_PAINT_CONTEXT, WEIGHT_PAINT_CONTEXT,
};
use crate::viewport_chrome::table_popup::TablePopup;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ViewportPopup {
    Overlays,
    Shading,
    Gizmos,
    ObjectTypes,
    Snapping,
    Proportional,
    PivotPoint,
    TransformOrientations,
    ToolOptions,
    SculptSnapping,
    SculptAutomasking,
    LastOperation,
    Table(TablePopup),
    ModeOverlays(ModeOverlay),
}

impl ViewportPopup {
    pub const FIXED: [Self; 11] = [
        Self::Overlays,
        Self::Shading,
        Self::Gizmos,
        Self::ObjectTypes,
        Self::Snapping,
        Self::Proportional,
        Self::PivotPoint,
        Self::TransformOrientations,
        Self::ToolOptions,
        Self::SculptSnapping,
        Self::SculptAutomasking,
    ];

    pub fn every() -> impl Iterator<Item = Self> {
        Self::FIXED
            .into_iter()
            .chain(TABLE_POPUPS.into_iter().map(Self::Table))
            .chain(ModeOverlay::ALL.into_iter().map(Self::ModeOverlays))
    }

    pub fn popup_id(self) -> &'static str {
        match self {
            Self::Overlays => "VIEW3D_PT_overlay",
            Self::Shading => "VIEW3D_PT_shading",
            Self::Gizmos => "VIEW3D_PT_gizmo_display",
            Self::ObjectTypes => "VIEW3D_PT_object_type_visibility",
            Self::Snapping => "VIEW3D_PT_snapping",
            Self::Proportional => "VIEW3D_PT_proportional_edit",
            Self::PivotPoint => "VIEW3D_PT_pivot_point",
            Self::TransformOrientations => "VIEW3D_PT_transform_orientations",
            Self::ToolOptions => "VIEW3D_PT_tools_options",
            Self::SculptSnapping => "VIEW3D_PT_sculpt_snapping",
            Self::SculptAutomasking => "VIEW3D_PT_sculpt_automasking",
            Self::LastOperation => LAST_OPERATION_PANEL_ID,
            Self::Table(table) => table.panel_id,
            Self::ModeOverlays(overlay) => overlay.popup_id(),
        }
    }

    pub fn width_units(self) -> f32 {
        if self == Self::LastOperation {
            return LAST_OPERATION_WIDTH_UNITS;
        }

        static WIDTHS: OnceLock<HashMap<&'static str, f32>> = OnceLock::new();

        WIDTHS
            .get_or_init(|| DECLARED_WIDTH_UNITS.iter().copied().collect())
            .get(self.popup_id())
            .copied()
            .unwrap_or_else(|| reference_scale_roots().default_popover_width_units())
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Overlays => "Overlays",
            Self::Shading => "Shading",
            Self::Gizmos => "Gizmos",
            Self::ObjectTypes => "Selectability & Visibility",
            Self::Snapping => "Snapping",
            Self::Proportional => "Proportional Editing",
            Self::PivotPoint => "Transform Pivot Point",
            Self::TransformOrientations => "Transform Orientations",
            Self::ToolOptions => "Options",
            Self::SculptSnapping => "Snapping",
            Self::SculptAutomasking => "Auto-Masking",
            Self::LastOperation => "Adjust Last Operation",
            Self::Table(table) => table.title,
            Self::ModeOverlays(overlay) => overlay.title(),
        }
    }
}

const LAST_OPERATION_WIDTH_UNITS: f32 = 15.0;

pub const DECLARED_WIDTH_UNITS: [(&str, f32); 24] = [
    ("VIEW3D_PT_curves_sculpt_grow_shrink_scaling", 12.0),
    ("VIEW3D_PT_gizmo_display", 8.0),
    ("VIEW3D_PT_object_type_visibility", 8.0),
    ("VIEW3D_PT_overlay", 14.0),
    ("VIEW3D_PT_overlay_edit_mesh", 14.0),
    ("VIEW3D_PT_overlay_weight_paint", 12.0),
    ("VIEW3D_PT_proportional_edit", 8.0),
    ("VIEW3D_PT_sculpt_automasking", 10.0),
    ("VIEW3D_PT_sculpt_dyntopo", 12.0),
    ("VIEW3D_PT_sculpt_options", 13.0),
    ("VIEW3D_PT_sculpt_symmetry", 13.0),
    ("VIEW3D_PT_sculpt_voxel_remesh", 12.0),
    ("VIEW3D_PT_shading", 12.0),
    ("VIEW3D_PT_slots_color_attributes", 12.0),
    ("VIEW3D_PT_slots_vertex_groups", 12.0),
    ("VIEW3D_PT_tools_brush_display", 15.0),
    ("VIEW3D_PT_tools_brush_settings_advanced", 14.0),
    ("VIEW3D_PT_tools_brush_stroke", 14.0),
    ("VIEW3D_PT_tools_brush_texture", 13.0),
    ("VIEW3D_PT_tools_grease_pencil_v3_brush_advanced", 13.0),
    ("VIEW3D_PT_tools_grease_pencil_v3_brush_fill_advanced", 14.0),
    ("VIEW3D_PT_tools_grease_pencil_v3_brush_stroke", 12.0),
    ("VIEW3D_PT_tools_mask_texture", 13.0),
    ("VIEW3D_PT_transform_orientations", 8.0),
];

pub const TABLE_POPUPS: [TablePopup; 41] = [
    TEXTURE_PAINT_MASKING,
    COLOR_ATTRIBUTE_SLOTS,
    VERTEX_GROUP_SLOTS,
    TEXTURE_PAINT_SLOTS,
    TOOL_HEADER_POPUP,
    BRUSH_SETTINGS,
    BRUSH_TEXTURE,
    BRUSH_TEXTURE_MASK,
    BRUSH_STROKE,
    BRUSH_FALLOFF,
    BRUSH_CURSOR,
    CURVES_ADD_SHAPE,
    CURVES_GROW_SHRINK_SCALING,
    CURVES_PARAMETER_FALLOFF,
    SCULPT_SYMMETRY,
    SCULPT_DYNTOPO,
    SCULPT_REMESH,
    SCULPT_OPTIONS,
    VERTEX_PAINT_SYMMETRY,
    VERTEX_PAINT_OPTIONS,
    WEIGHT_PAINT_SYMMETRY,
    WEIGHT_PAINT_OPTIONS,
    IMAGE_PAINT_OPTIONS,
    IMAGE_PAINT_TILING,
    SCULPT_CONTEXT,
    VERTEX_PAINT_CONTEXT,
    WEIGHT_PAINT_CONTEXT,
    TEXTURE_PAINT_CONTEXT,
    STROKE_ADVANCED,
    STROKE_FILL_ADVANCED,
    STROKE_SETTINGS,
    STROKE_SCULPT_BRUSH,
    STROKE_WEIGHT_OPTIONS,
    STROKE_PLACEMENT,
    STROKE_LOCK,
    STROKE_MULTI_FRAME,
    STROKE_AUTOMASKING,
    STROKE_LAYERS,
    STROKE_MATERIALS,
    STROKE_THICKNESS,
    STROKE_COLOR,
];

pub const TOOL_HEADER_PANEL_ID: &str = "VIEW3D_PT_tools_active";

pub const TOOL_HEADER_POPUP: TablePopup = TablePopup { panel_id: TOOL_HEADER_PANEL_ID, title: "Tool Settings" };

pub const BRUSH_SETTINGS: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_tools_brush_settings_advanced", title: "Brush" };

pub const BRUSH_TEXTURE: TablePopup = TablePopup { panel_id: "VIEW3D_PT_tools_brush_texture", title: "Texture" };

pub const BRUSH_TEXTURE_MASK: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_tools_mask_texture", title: "Texture Mask" };

pub const BRUSH_STROKE: TablePopup = TablePopup { panel_id: "VIEW3D_PT_tools_brush_stroke", title: "Stroke" };

pub const BRUSH_FALLOFF: TablePopup = TablePopup { panel_id: "VIEW3D_PT_tools_brush_falloff", title: "Falloff" };

pub const BRUSH_CURSOR: TablePopup = TablePopup { panel_id: "VIEW3D_PT_tools_brush_display", title: "Cursor" };

pub const CURVES_ADD_SHAPE: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_curves_sculpt_add_shape", title: "Curve Shape" };

pub const CURVES_GROW_SHRINK_SCALING: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_curves_sculpt_grow_shrink_scaling", title: "Scaling" };

pub const CURVES_PARAMETER_FALLOFF: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_curves_sculpt_parameter_falloff", title: "Curve Falloff" };

pub const SCULPT_SYMMETRY: TablePopup = TablePopup { panel_id: "VIEW3D_PT_sculpt_symmetry", title: "Symmetry" };

pub const SCULPT_DYNTOPO: TablePopup = TablePopup { panel_id: "VIEW3D_PT_sculpt_dyntopo", title: "Dyntopo" };

pub const SCULPT_REMESH: TablePopup = TablePopup { panel_id: "VIEW3D_PT_sculpt_voxel_remesh", title: "Remesh" };

pub const SCULPT_OPTIONS: TablePopup = TablePopup { panel_id: "VIEW3D_PT_sculpt_options", title: "Options" };

pub const VERTEX_PAINT_SYMMETRY: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_tools_vertexpaint_symmetry", title: "Symmetry" };

pub const VERTEX_PAINT_OPTIONS: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_tools_vertexpaint_options", title: "Options" };

pub const WEIGHT_PAINT_SYMMETRY: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_tools_weightpaint_symmetry", title: "Symmetry" };

pub const WEIGHT_PAINT_OPTIONS: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_tools_weightpaint_options", title: "Options" };

pub const IMAGE_PAINT_OPTIONS: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_tools_imagepaint_options", title: "Options" };

pub const IMAGE_PAINT_TILING: TablePopup =
    TablePopup { panel_id: "IMAGE_PT_tools_imagepaint_symmetry", title: "Tiling" };

pub const IMAGE_PAINT_PANELS_TAB: &str = "sidebar.image.paint";

pub const COLOR_ATTRIBUTE_SLOTS: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_slots_color_attributes", title: "Color Attributes" };

pub const VERTEX_GROUP_SLOTS: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_slots_vertex_groups", title: "Vertex Groups" };

pub const TEXTURE_PAINT_SLOTS: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_slots_projectpaint", title: "Texture Slots" };

pub const TEXTURE_PAINT_MASKING: TablePopup = TablePopup { panel_id: "VIEW3D_PT_mask", title: "Masking" };

pub const STROKE_ADVANCED: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_tools_grease_pencil_v3_brush_advanced", title: "Advanced" };

pub const STROKE_FILL_ADVANCED: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_tools_grease_pencil_v3_brush_fill_advanced", title: "Advanced" };

pub const STROKE_SETTINGS: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_tools_grease_pencil_v3_brush_stroke", title: "Stroke" };

pub const STROKE_SCULPT_BRUSH: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_tools_grease_pencil_sculpt_brush_popover", title: "Brush" };

pub const STROKE_WEIGHT_OPTIONS: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_tools_grease_pencil_weight_options", title: "Options" };

pub const STROKE_PLACEMENT: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_grease_pencil_origin", title: "Stroke Placement" };

pub const STROKE_LOCK: TablePopup = TablePopup { panel_id: "VIEW3D_PT_grease_pencil_lock", title: "Drawing Plane" };

pub const STROKE_MULTI_FRAME: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_grease_pencil_multi_frame", title: "Multi Frame" };

pub const STROKE_AUTOMASKING: TablePopup =
    TablePopup { panel_id: "VIEW3D_PT_grease_pencil_sculpt_automasking", title: "Auto-Masking" };

pub const STROKE_LAYERS: TablePopup = TablePopup { panel_id: "TOPBAR_PT_grease_pencil_layers", title: "Layers" };

pub const STROKE_THICKNESS: TablePopup =
    TablePopup { panel_id: "TOPBAR_PT_gpencil_primitive", title: "Thickness Profile" };

pub const STROKE_COLOR: TablePopup =
    TablePopup { panel_id: "TOPBAR_PT_grease_pencil_vertex_color", title: "Color Attribute" };

pub const STROKE_MATERIALS: TablePopup =
    TablePopup { panel_id: "TOPBAR_PT_grease_pencil_materials", title: "Materials" };
