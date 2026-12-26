use std::collections::{BTreeMap, HashMap};

use crate::image_editor::image_area_settings::ShownChannels;
use crate::image_editor::image_editor_shown::{
    HistogramShown, ImageDetails, ImageViewsShown, RenderSlotsShown, ScopeRequest, ScopesShown, ShownSampledPixel,
    StretchRequest, UvSculptShown,
};
use crate::image_editor::node_gizmo_shown::NodeGizmoShown;
use crate::mask_overlay::mask_canvas_shown::MaskCanvasShown;
use crate::region::annotation_panel::AnnotationPanelShown;
use crate::region::live_property::LiveProperty;
use melyth_engine_session::uv_layout::UvStitchPreview;
use melyth_engine_session::uv_layout_request::StitchPreviewRequest;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

pub const CORNER_VERTEX_SELECTED: u8 = 1;
pub const CORNER_EDGE_SELECTED: u8 = 2;
pub const CORNER_PINNED: u8 = 4;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageEntry {
    pub id: u64,
    pub name: String,
    pub is_dirty: bool,
    pub is_render_result: bool,
    pub is_viewer: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShownPicture {
    pub image: u64,
    pub width_pixels: u32,
    pub height_pixels: u32,
    pub display_aspect: [f32; 2],
    pub has_pixels: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UvSelectModeShown {
    #[default]
    Vertex,
    Edge,
    Face,
}

impl UvSelectModeShown {
    pub const ALL: [Self; 3] = [Self::Vertex, Self::Edge, Self::Face];

    pub fn identifier(self) -> &'static str {
        match self {
            Self::Vertex => "vertex",
            Self::Edge => "edge",
            Self::Face => "face",
        }
    }

    pub fn from_identifier(identifier: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.identifier() == identifier)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UvStickyShown {
    Disabled,
    #[default]
    SharedLocation,
    SharedVertex,
}

impl UvStickyShown {
    pub const ALL: [Self; 3] = [Self::Disabled, Self::SharedLocation, Self::SharedVertex];

    pub fn identifier(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::SharedLocation => "shared_location",
            Self::SharedVertex => "shared_vertex",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Disabled => "Disabled",
            Self::SharedLocation => "Shared Location",
            Self::SharedVertex => "Shared Vertex",
        }
    }

    pub fn from_identifier(identifier: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|sticky| sticky.identifier() == identifier)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UvToolsShown {
    pub sync_select: bool,
    pub select_mode: UvSelectModeShown,
    pub mesh_select_modes: [bool; 3],
    pub select_island: bool,
    pub sticky: UvStickyShown,
    pub use_snap: bool,
    pub snap_increment: bool,
    pub snap_grid: bool,
    pub snap_vertex: bool,
    pub pivot: String,
    pub pivot_options: Vec<ChoiceOption>,
    pub proportional: bool,
    pub proportional_falloff: String,
    pub falloff_options: Vec<ChoiceOption>,
    pub uv_maps: Vec<String>,
    pub active_uv_map: Option<String>,
    pub use_custom_region: bool,
    pub custom_region: [f32; 4],
    pub show_same_image: bool,
    pub snap_base: String,
    pub snap_base_options: Vec<ChoiceOption>,
    pub snap_affects_move: bool,
    pub snap_affects_rotate: bool,
    pub snap_affects_scale: bool,
    pub snap_rotation_increment_degrees: f32,
    pub snap_rotation_precision_degrees: f32,
    pub proportional_connected: bool,
    pub proportional_size: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UvMeshShown {
    pub object: String,
    pub corner_counts: Vec<u32>,
    pub uvs: Vec<[f32; 2]>,
    pub corner_flags: Vec<u8>,
    pub face_selected: Vec<bool>,
    pub active_face: Option<usize>,
    pub modified_edges: Vec<[f32; 4]>,
    pub stretch_colours: Vec<[f32; 3]>,
}

impl UvMeshShown {
    pub fn corner_has(&self, corner: usize, flag: u8) -> bool {
        self.corner_flags.get(corner).is_some_and(|flags| flags & flag != 0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaintHeaderRow {
    pub path: String,
    pub label: String,
    pub value: ShownValue,
    pub control: PropertyControl,
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaskLayerShown {
    pub name: String,
    pub alpha: f32,
    pub invert: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaskShown {
    pub masks: BTreeMap<u64, String>,
    pub active: Option<u64>,
    pub frame_start: i32,
    pub frame_end: i32,
    pub layers: Vec<MaskLayerShown>,
    pub active_layer: Option<usize>,
    pub has_active_spline: bool,
    pub has_active_point: bool,
    pub live: HashMap<String, LiveProperty>,
    pub canvas: MaskCanvasShown,
}

impl MaskShown {
    pub fn active_name(&self) -> Option<&str> {
        self.masks.get(&self.active?).map(String::as_str)
    }

    pub fn has_mask(&self, id: u64) -> bool {
        self.masks.contains_key(&id)
    }

    pub fn active_layer_shown(&self) -> Option<&MaskLayerShown> {
        self.layers.get(self.active_layer?)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageEditorSnapshot {
    pub is_uv_editor: bool,
    pub in_edit_mode: bool,
    pub in_texture_paint: bool,
    pub images: Store<ImageEntry>,
    pub active_texture_image: Option<u64>,
    pub picture: Option<ShownPicture>,
    pub uv_tools: UvToolsShown,
    pub uv_meshes: Vec<UvMeshShown>,
    pub uv_stitch: Option<UvStitchPreview>,
    pub details: Option<ImageDetails>,
    pub views: ImageViewsShown,
    pub render_slots: RenderSlotsShown,
    pub render_size: [u32; 2],
    pub picture_metadata: Vec<(String, String)>,
    pub colour_spaces: Vec<String>,
    pub uv_sculpt: UvSculptShown,
    pub active_paint_tool: Option<String>,
    pub paint_header: Vec<PaintHeaderRow>,
    pub clones_from_image: bool,
    pub paint_popovers: Vec<(String, String)>,
    pub sample: Option<ShownSampledPixel>,
    pub scopes: Option<ScopesShown>,
    pub sample_line_histogram: Option<HistogramShown>,
    pub node_gizmo: Option<NodeGizmoShown>,
    pub holds_other_areas_during_drag: bool,
    pub mask: MaskShown,
    pub annotation: AnnotationPanelShown,
    pub answered: SnapshotRequest,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SnapshotRequest {
    pub is_uv_editor: bool,
    pub in_paint_mode: bool,
    pub edits_masks: bool,
    pub shown_image: Option<u64>,
    pub channels: ShownChannels,
    pub wants_uv_layout: bool,
    pub modified_edges: bool,
    pub stretch: Option<StretchRequest>,
    pub stitch: Option<StitchPreviewRequest>,
    pub sample_pixel: Option<[u32; 2]>,
    pub sample_size: u32,
    pub scopes: Option<ScopeRequest>,
    pub sample_line: Option<[[f32; 2]; 2]>,
    pub node_gizmo_points_per_pixel: Option<f32>,
}

impl ImageEditorSnapshot {
    pub fn image_named(&self, image: u64) -> Option<&ImageEntry> {
        self.images.by_id(image)
    }

    pub fn shown_entry(&self) -> Option<&ImageEntry> {
        let image = self.answered.shown_image.or_else(|| self.picture.as_ref().map(|picture| picture.image))?;

        self.image_named(image)
    }

    pub fn shows_render_result(&self) -> bool {
        self.shown_entry().is_some_and(|entry| entry.is_render_result)
    }

    pub fn shows_render(&self) -> bool {
        self.shown_entry().is_some_and(|entry| entry.is_render_result || entry.is_viewer)
    }

    pub fn shows_compositing(&self) -> bool {
        self.shown_entry().is_some_and(|entry| entry.is_viewer && !entry.is_render_result)
    }

    pub fn shows_uv_editing(&self) -> bool {
        self.is_uv_editor && self.in_edit_mode && !self.shows_render()
    }

    pub fn selected_uv_median(&self) -> Option<[f32; 2]> {
        let mut sum = [0.0_f64; 2];
        let mut count = 0_u32;

        for mesh in &self.uv_meshes {
            for (corner, uv) in mesh.uvs.iter().enumerate() {
                if mesh.corner_has(corner, CORNER_VERTEX_SELECTED) {
                    sum[0] += f64::from(uv[0]);
                    sum[1] += f64::from(uv[1]);
                    count += 1;
                }
            }
        }

        (count > 0).then(|| [(sum[0] / f64::from(count)) as f32, (sum[1] / f64::from(count)) as f32])
    }

    pub fn selected_uv_bounds(&self) -> Option<([f32; 2], [f32; 2])> {
        let mut bounds: Option<([f32; 2], [f32; 2])> = None;

        for mesh in &self.uv_meshes {
            for (corner, uv) in mesh.uvs.iter().enumerate() {
                if !mesh.corner_has(corner, CORNER_VERTEX_SELECTED) {
                    continue;
                }

                bounds = Some(match bounds {
                    Some((low, high)) => {
                        ([low[0].min(uv[0]), low[1].min(uv[1])], [high[0].max(uv[0]), high[1].max(uv[1])])
                    }
                    None => (*uv, *uv),
                });
            }
        }

        bounds
    }
}

impl StoredBlock for ImageEntry {
    type Key = u64;

    fn store_key(&self) -> u64 {
        self.id
    }
}
