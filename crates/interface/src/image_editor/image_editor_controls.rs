use melyth_action_values::operator_connection::OperatorId;

use crate::image_editor::image_area_settings::SidebarTab;
use crate::image_editor::image_editor_snapshot::UvSelectModeShown;
use crate::image_editor::image_menu_item::ImageMenuItem;
use crate::image_editor::image_menu_table::ImageMenuName;

pub const MODE_MENU: &str = "image_editor.mode";
pub const VIEW_MENU: &str = "menu.IMAGE_MT_view";
pub const SELECT_MENU: &str = "menu.IMAGE_MT_select";
pub const UV_MENU: &str = "menu.IMAGE_MT_uvs";
pub const IMAGE_MENU: &str = "menu.IMAGE_MT_image";
pub const IMAGE_BROWSE: &str = "image_editor.image_browse";
pub const IMAGE_NAME: &str = "image_editor.image_name";
pub const IMAGE_UNLINK: &str = "image_editor.image_unlink";
pub const IMAGE_NEW: &str = OperatorId::IMAGE_NEW.idname();
pub const IMAGE_OPEN: &str = OperatorId::IMAGE_OPEN.idname();
pub const PIN: &str = "image_editor.pin";
pub const SHOW_GIZMO: &str = "image_editor.show_gizmo";
pub const GIZMO_MENU: &str = "image_editor.gizmo_menu";
pub const SHOW_OVERLAYS: &str = "image_editor.show_overlays";
pub const OVERLAY_MENU: &str = "image_editor.overlay_menu";
pub const DISPLAY_CHANNELS: &str = "image_editor.display_channels";
pub const GIZMO_ZOOM: &str = "image_editor.gizmo_zoom";
pub const GIZMO_VIEW_ALL: &str = "image_editor.gizmo_view_all";

pub const SYNC_SELECT: &str = "tool_settings.uv.sync_select";
pub const UV_SELECT_MODE: &str = "tool_settings.uv.select_mode";
pub const MESH_SELECT_MODE_PREFIX: &str = "image_editor.mesh_select_mode.";
pub const SELECT_ISLAND: &str = "tool_settings.uv.select_island";
pub const STICKY_SELECT: &str = "tool_settings.uv.sticky";
pub const PIVOT_POINT: &str = "tool_settings.transform_pivot_point";
pub const USE_SNAP: &str = "tool_settings.uv.use_snap";
pub const SNAP_MENU: &str = "image_editor.snap_menu";
pub const PROPORTIONAL_EDIT: &str = "tool_settings.use_proportional_edit";
pub const PROPORTIONAL_FALLOFF: &str = "tool_settings.proportional_edit_falloff";
pub const UV_MAP: &str = "mesh.uv_map";

pub const SIDEBAR_TAB: &str = "image_editor.sidebar_tab";
pub const UV_VERTEX_X: &str = "image_editor.uv_vertex.x";
pub const UV_VERTEX_Y: &str = "image_editor.uv_vertex.y";
pub const UV_CURSOR_X: &str = "image_editor.uv_cursor.x";
pub const UV_CURSOR_Y: &str = "image_editor.uv_cursor.y";
pub const DISPLAY_ASPECT_X: &str = "image_editor.display_aspect.x";
pub const DISPLAY_ASPECT_Y: &str = "image_editor.display_aspect.y";
pub const SHOW_REPEAT: &str = "image_editor.show_repeat";
pub const SHOW_PIXEL_COORDINATES: &str = "image_editor.show_pixel_coords";

pub const MASK_BROWSE: &str = "image_editor.mask_browse";
pub const MASK_UNLINK: &str = "image_editor.mask_unlink";
pub const MASK_NAME: &str = "image_editor.mask_name";
pub const MASK_FRAME_START: &str = "image_editor.mask.frame_start";
pub const MASK_FRAME_END: &str = "image_editor.mask.frame_end";
pub const MASK_LAYER_ALPHA: &str = "image_editor.mask_layer.alpha";
pub const MASK_LAYER_INVERT: &str = "image_editor.mask_layer.invert";
pub const MASK_LAYER_ROW_PREFIX: &str = "image_editor.mask_layers.row.";
pub const MASK_LAYER_MOVE_UP: &str = "mask.layer_move.up";
pub const MASK_LAYER_MOVE_DOWN: &str = "mask.layer_move.down";
pub const MASK_SELECT_MENU: &str = "menu.MASK_MT_select";
pub const MASK_ADD_MENU: &str = "menu.MASK_MT_add";
pub const MASK_MENU: &str = "menu.MASK_MT_mask";
pub const MASK_MENUS_ARRIVE: &str = "#2300";

pub const IMAGE_ICON: &str = "IMAGE_DATA";
pub const NEW_ICON: &str = "ADD";
pub const OPEN_ICON: &str = "FILE_FOLDER";
pub const UNLINK_ICON: &str = "X";
pub const PINNED_ICON: &str = "PINNED";
pub const UNPINNED_ICON: &str = "UNPINNED";
pub const GIZMO_ICON: &str = "GIZMO";
pub const OVERLAY_ICON: &str = "OVERLAY";
pub const SYNC_SELECT_ICON: &str = "UV_SYNC_SELECT";
pub const UV_VERTEX_ICON: &str = "UV_VERTEXSEL";
pub const UV_EDGE_ICON: &str = "UV_EDGESEL";
pub const UV_FACE_ICON: &str = "UV_FACESEL";
pub const MESH_VERTEX_ICON: &str = "VERTEXSEL";
pub const MESH_EDGE_ICON: &str = "EDGESEL";
pub const MESH_FACE_ICON: &str = "FACESEL";
pub const ISLAND_ICON: &str = "UV_ISLANDSEL";
pub const STICKY_ICON: &str = "STICKY_UVS_LOC";
pub const SNAP_OFF_ICON: &str = "SNAP_OFF";
pub const SNAP_ON_ICON: &str = "SNAP_ON";
pub const SNAP_INCREMENT_ICON: &str = "SNAP_INCREMENT";
pub const SNAP_GRID_ICON: &str = "SNAP_GRID";
pub const SNAP_VERTEX_ICON: &str = "SNAP_VERTEX";
pub const DUPLICATE_ICON: &str = "DUPLICATE";
pub const PROPORTIONAL_OFF_ICON: &str = "PROP_OFF";
pub const PROPORTIONAL_ON_ICON: &str = "PROP_ON";
pub const UV_MAP_ICON: &str = "GROUP_UVS";
pub const ZOOM_ICON: &str = "VIEW_ZOOM";
pub const FRAME_ALL_ICON: &str = "HOME";
pub const PANEL_OPEN_ICON: &str = "DOWNARROW_HLT";

pub const VIEW_MODE_ICON: &str = "IMAGE";
pub const PAINT_MODE_ICON: &str = "TPAINT_HLT";
pub const MASK_MODE_ICON: &str = "MOD_MASK";
pub const RENDER_RESULT_ICON: &str = "RENDER_RESULT";

pub const TOOL_PREFIX: &str = "image_editor.tool.";
pub const TOOL_GROUP_PREFIX: &str = "image_editor.tool_group.";

pub const OVERLAY_SHOW_GRID: &str = "image_editor.overlay.show_grid";
pub const OVERLAY_SHOW_GRID_OVER_IMAGE: &str = "image_editor.overlay.grid_over_image";
pub const OVERLAY_GRID_SHAPE: &str = "image_editor.overlay.grid_shape";
pub const OVERLAY_SUBDIVISIONS_X: &str = "image_editor.overlay.subdivisions_x";
pub const OVERLAY_SUBDIVISIONS_Y: &str = "image_editor.overlay.subdivisions_y";
pub const OVERLAY_TILES_X: &str = "image_editor.overlay.tiles_x";
pub const OVERLAY_TILES_Y: &str = "image_editor.overlay.tiles_y";
pub const OVERLAY_SHOW_STRETCH: &str = "image_editor.overlay.show_stretch";
pub const OVERLAY_STRETCH_KIND: &str = "image_editor.overlay.stretch_kind";
pub const OVERLAY_STRETCH_OPACITY: &str = "image_editor.overlay.stretch_opacity";
pub const OVERLAY_UV_OPACITY: &str = "image_editor.overlay.uv_opacity";
pub const OVERLAY_EDGE_DISPLAY: &str = "image_editor.overlay.edge_display";
pub const OVERLAY_SHOW_MODIFIED_EDGES: &str = "image_editor.overlay.show_modified_edges";
pub const OVERLAY_SHOW_FACES: &str = "image_editor.overlay.show_faces";
pub const OVERLAY_SHOW_UV: &str = "image_editor.overlay.show_uv";
pub const OVERLAY_UV_FACE_OPACITY: &str = "image_editor.overlay.uv_face_opacity";
pub const OVERLAY_UV_EDGE_OPACITY: &str = "image_editor.overlay.uv_edge_opacity";
pub const OVERLAY_SHOW_METADATA: &str = "image_editor.overlay.show_metadata";
pub const OVERLAY_SHOW_TEXT_INFO: &str = "image_editor.overlay.show_text_info";
pub const OVERLAY_SHOW_RENDER_REGION: &str = "image_editor.overlay.show_render_region";
pub const OVERLAY_PASSEPARTOUT: &str = "image_editor.overlay.passepartout";
pub const OVERLAY_SHOW_MASK_SPLINE: &str = "image_editor.overlay.show_mask_spline";
pub const OVERLAY_MASK_DISPLAY: &str = "image_editor.overlay.mask_display";
pub const OVERLAY_SHOW_MASK_OVERLAY: &str = "image_editor.overlay.show_mask_overlay";
pub const OVERLAY_MASK_OVERLAY_MODE: &str = "image_editor.overlay.mask_overlay_mode";
pub const OVERLAY_MASK_BLEND_FACTOR: &str = "image_editor.overlay.mask_blend_factor";
pub const GIZMO_SHOW_NAVIGATE: &str = "image_editor.gizmo.show_navigate";
pub const GIZMO_SHOW_ACTIVE_NODE: &str = "image_editor.gizmo.show_active_node";

pub const SNAP_TARGET_INCREMENT: &str = "image_editor.snap.increment";
pub const SNAP_TARGET_GRID: &str = "image_editor.snap.grid";
pub const SNAP_TARGET_VERTEX: &str = "image_editor.snap.vertex";
pub const SNAP_BASE: &str = "image_editor.snap.base";
pub const SNAP_AFFECT_MOVE: &str = "image_editor.snap.affect_move";
pub const SNAP_AFFECT_ROTATE: &str = "image_editor.snap.affect_rotate";
pub const SNAP_AFFECT_SCALE: &str = "image_editor.snap.affect_scale";
pub const SNAP_ROTATION_INCREMENT: &str = "image_editor.snap.rotation_increment";
pub const SNAP_ROTATION_PRECISION: &str = "image_editor.snap.rotation_precision";
pub const PROPORTIONAL_MENU: &str = "image_editor.proportional_menu";
pub const PROPORTIONAL_CONNECTED: &str = "image_editor.proportional.connected";
pub const PROPORTIONAL_SIZE: &str = "image_editor.proportional.size";

pub const SAMPLE_SIZE: &str = "image_editor.tool_settings.sample_size";
pub const TOOL_SELECT_MODE: &str = "image_editor.tool_settings.select_mode";
pub const TOOL_CIRCLE_RADIUS: &str = "image_editor.tool_settings.circle_radius";
pub const SCULPT_SIZE: &str = "image_editor.sculpt.size";
pub const SCULPT_STRENGTH: &str = "image_editor.sculpt.strength";
pub const SCULPT_FALLOFF: &str = "image_editor.sculpt.falloff";
pub const SCULPT_FALLOFF_CURVE: &str = "image_editor.sculpt.falloff_curve";
pub const SCULPT_OPTIONS: &str = "image_editor.sculpt.options";
pub const SCULPT_LOCK_BORDERS: &str = "image_editor.sculpt.lock_borders";
pub const SCULPT_ALL_ISLANDS: &str = "image_editor.sculpt.all_islands";
pub const SCULPT_RELAX_METHOD: &str = "image_editor.sculpt.relax_method";

pub const NEW_IMAGE_NAME: &str = "image_editor.new_image.name";
pub const NEW_IMAGE_WIDTH: &str = "image_editor.new_image.width";
pub const NEW_IMAGE_HEIGHT: &str = "image_editor.new_image.height";
pub const NEW_IMAGE_KIND: &str = "image_editor.new_image.generated_type";
pub const NEW_IMAGE_COLOUR: &str = "image_editor.new_image.color";
pub const NEW_IMAGE_ALPHA: &str = "image_editor.new_image.alpha";
pub const NEW_IMAGE_FLOAT: &str = "image_editor.new_image.float";
pub const NEW_IMAGE_TILED: &str = "image_editor.new_image.tiled";
pub const RESIZE_WIDTH: &str = "image_editor.resize_image.width";
pub const RESIZE_HEIGHT: &str = "image_editor.resize_image.height";
pub const DIALOG_CANCEL: &str = "image_editor.dialog.cancel";
pub const DIALOG_CONFIRM: &str = "image_editor.dialog.confirm";

pub const IMAGE_SOURCE: &str = "image_editor.image.source";
pub const IMAGE_FILEPATH: &str = "image_editor.image.filepath";
pub const IMAGE_PACK_TOGGLE: &str = "image_editor.image.pack";
pub const IMAGE_FILE_BROWSE: &str = OperatorId::IMAGE_REPLACE.idname();
pub const IMAGE_RELOAD: &str = "image_editor.image.reload";
pub const IMAGE_SAVE: &str = "image_editor.image.save";
pub const GENERATED_WIDTH: &str = "image_editor.image.generated_width";
pub const GENERATED_HEIGHT: &str = "image_editor.image.generated_height";
pub const GENERATED_FLOAT: &str = "image_editor.image.generated_float";
pub const GENERATED_KIND: &str = "image_editor.image.generated_type";
pub const GENERATED_COLOUR: &str = "image_editor.image.generated_color";
pub const COLOUR_SPACE: &str = "image_editor.image.colour_space";
pub const ALPHA_MODE: &str = "image_editor.image.alpha_mode";
pub const HALF_PRECISION: &str = "image_editor.image.half_precision";
pub const VIEW_AS_RENDER: &str = "image_editor.image.view_as_render";
pub const SEAM_MARGIN: &str = "image_editor.image.seam_margin";
pub const ANIMATED_FRAMES: &str = "image_editor.image.frame_duration";
pub const ANIMATED_START: &str = "image_editor.image.frame_start";
pub const ANIMATED_OFFSET: &str = "image_editor.image.frame_offset";
pub const ANIMATED_CYCLIC: &str = "image_editor.image.use_cyclic";
pub const ANIMATED_AUTO_REFRESH: &str = "image_editor.image.use_auto_refresh";
pub const ANIMATED_DEINTERLACE: &str = "image_editor.image.use_deinterlace";
pub const MATCH_MOVIE_LENGTH: &str = OperatorId::IMAGE_MATCH_MOVIE_LENGTH.idname();
pub const MOVIE_DRIVER_INSTALL: &str = "image_editor.image.install_movie_driver";
pub const USE_MULTIVIEW: &str = "image_editor.image.use_multiview";
pub const VIEWS_FORMAT: &str = "image_editor.image.views_format";
pub const STEREO_DISPLAY_MODE: &str = "image_editor.image.stereo_display_mode";
pub const STEREO_ANAGLYPH: &str = "image_editor.image.stereo_anaglyph_type";
pub const STEREO_INTERLACE: &str = "image_editor.image.stereo_interlace_type";
pub const STEREO_INTERLACE_SWAP: &str = "image_editor.image.stereo_interlace_swap";
pub const STEREO_CROSSEYED: &str = "image_editor.image.stereo_crosseyed";
pub const STEREO_SQUEEZED: &str = "image_editor.image.stereo_squeezed_frame";
pub const TILE_ROW_PREFIX: &str = "image_editor.tiles.row.";
pub const TILE_ADD: &str = "image_editor.tiles.add";
pub const TILE_REMOVE: &str = "image_editor.tiles.remove";
pub const TILE_FILL: &str = "image_editor.tiles.fill";
pub const SLOT_ROW_PREFIX: &str = "image_editor.render_slots.row.";
pub const SLOT_ADD: &str = "image_editor.render_slots.add";
pub const SLOT_REMOVE: &str = "image_editor.render_slots.remove";
pub const SLOT_RENAME: &str = "image_editor.render_slots.rename";
pub const RENDER_SLOT_MENU: &str = "image_editor.render_layers.slot";
pub const RENDER_PASS_MENU: &str = "image_editor.render_layers.pass";
pub const RENDER_VIEW_MENU: &str = "image_editor.render_layers.view";
pub const RENDER_STEREO: &str = "image_editor.render_layers.show_stereo_3d";
pub const IMAGE_VIEW_MENU: &str = "image_editor.image_views.view";
pub const IMAGE_STEREO: &str = "image_editor.image_views.show_stereo_3d";

pub const HISTOGRAM_MODE: &str = "image_editor.histogram.mode";
pub const HISTOGRAM_LINE: &str = "image_editor.histogram.show_line";
pub const WAVEFORM_ALPHA: &str = "image_editor.waveform_alpha";
pub const WAVEFORM_MODE: &str = "image_editor.waveform_mode";
pub const VECTORSCOPE_ALPHA: &str = "image_editor.vectorscope_alpha";
pub const SAMPLE_LINE_START: &str = "image_editor.sample_line";
pub const SAMPLE_LINE_MODE: &str = "image_editor.sample_histogram.mode";
pub const SAMPLE_LINE_LINE: &str = "image_editor.sample_histogram.show_line";
pub const SCOPE_FULL_SAMPLE: &str = "image_editor.use_full_resolution";
pub const SCOPE_ACCURACY: &str = "image_editor.accuracy";

pub const PAINT_POPOVER_PREFIX: &str = "menu.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageListKind {
    RenderSlots,
    Tiles,
    MaskLayers,
}

impl ImageListKind {
    pub fn press_of(self, index: u64) -> ImageEditorPress {
        match self {
            ImageListKind::RenderSlots => ImageEditorPress::SlotRow(index),
            ImageListKind::Tiles => ImageEditorPress::TileRow(index),
            ImageListKind::MaskLayers => ImageEditorPress::Mask(MaskPress::LayerRow(index)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskPress {
    NewMask,
    Unlink,
    LayerAdd,
    LayerRemove,
    LayerUp,
    LayerDown,
    LayerRow(u64),
}

impl MaskPress {
    pub fn operator_id(self) -> String {
        let fixed = match self {
            MaskPress::NewMask => OperatorId::MASK_NEW.idname(),
            MaskPress::Unlink => MASK_UNLINK,
            MaskPress::LayerAdd => OperatorId::MASK_LAYER_NEW.idname(),
            MaskPress::LayerRemove => OperatorId::MASK_LAYER_REMOVE.idname(),
            MaskPress::LayerUp => MASK_LAYER_MOVE_UP,
            MaskPress::LayerDown => MASK_LAYER_MOVE_DOWN,
            MaskPress::LayerRow(index) => return format!("{MASK_LAYER_ROW_PREFIX}{index}"),
        };

        fixed.to_owned()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageEditorPress {
    GroupTool { head: String, title: String },
    ImageUnlink,
    NewImage,
    GizmoZoom,
    GizmoViewAll,
    GizmoMenu,
    OverlayMenu,
    SnapMenu,
    ProportionalMenu,
    SculptOptions,
    DialogCancel,
    DialogConfirm,
    SlotAdd,
    SlotRemove,
    SlotRow(u64),
    RenderStereo,
    ImageStereo,
    SampleLineStart,
    PackToggle,
    Reload,
    Save,
    MatchMovieLength,
    MovieDriverInstall,
    TileAdd,
    TileRemove,
    TileFill,
    TileRow(u64),
    MeshSelectMode(UvSelectModeShown),
    Tool { title: String },
    PaintFlag { path: String },
    PaintPopover { panel: String },
    ShowSidebarTab(SidebarTab),
    OpenMenu(ImageMenuName),
    MenuItem(ImageMenuItem),
    Mask(MaskPress),
}

impl ImageEditorPress {
    pub fn operator_id(&self) -> String {
        let fixed = match self {
            ImageEditorPress::ImageUnlink => IMAGE_UNLINK,
            ImageEditorPress::NewImage => IMAGE_NEW,
            ImageEditorPress::GizmoZoom => GIZMO_ZOOM,
            ImageEditorPress::GizmoViewAll => GIZMO_VIEW_ALL,
            ImageEditorPress::GizmoMenu => GIZMO_MENU,
            ImageEditorPress::OverlayMenu => OVERLAY_MENU,
            ImageEditorPress::SnapMenu => SNAP_MENU,
            ImageEditorPress::ProportionalMenu => PROPORTIONAL_MENU,
            ImageEditorPress::SculptOptions => SCULPT_OPTIONS,
            ImageEditorPress::DialogCancel => DIALOG_CANCEL,
            ImageEditorPress::DialogConfirm => DIALOG_CONFIRM,
            ImageEditorPress::SlotAdd => SLOT_ADD,
            ImageEditorPress::SlotRemove => SLOT_REMOVE,
            ImageEditorPress::RenderStereo => RENDER_STEREO,
            ImageEditorPress::ImageStereo => IMAGE_STEREO,
            ImageEditorPress::SampleLineStart => SAMPLE_LINE_START,
            ImageEditorPress::PackToggle => IMAGE_PACK_TOGGLE,
            ImageEditorPress::Reload => IMAGE_RELOAD,
            ImageEditorPress::Save => IMAGE_SAVE,
            ImageEditorPress::MatchMovieLength => MATCH_MOVIE_LENGTH,
            ImageEditorPress::MovieDriverInstall => MOVIE_DRIVER_INSTALL,
            ImageEditorPress::TileAdd => TILE_ADD,
            ImageEditorPress::TileRemove => TILE_REMOVE,
            ImageEditorPress::TileFill => TILE_FILL,
            ImageEditorPress::SlotRow(index) => return format!("{SLOT_ROW_PREFIX}{index}"),
            ImageEditorPress::TileRow(index) => return format!("{TILE_ROW_PREFIX}{index}"),
            ImageEditorPress::MeshSelectMode(mode) => {
                return format!("{MESH_SELECT_MODE_PREFIX}{}", mode.identifier());
            }
            ImageEditorPress::Tool { title } => return format!("{TOOL_PREFIX}{title}"),
            ImageEditorPress::GroupTool { head, title } => return format!("{TOOL_GROUP_PREFIX}{head}:{title}"),
            ImageEditorPress::PaintFlag { path } => return path.clone(),
            ImageEditorPress::PaintPopover { panel } => return format!("{PAINT_POPOVER_PREFIX}{panel}"),
            ImageEditorPress::ShowSidebarTab(tab) => return format!("{SIDEBAR_TAB}:{}", tab.identifier()),
            ImageEditorPress::OpenMenu(menu) => return menu.popup_id(),
            ImageEditorPress::MenuItem(menu_item) => menu_item.key(),
            ImageEditorPress::Mask(press) => return press.operator_id(),
        };

        fixed.to_owned()
    }
}
