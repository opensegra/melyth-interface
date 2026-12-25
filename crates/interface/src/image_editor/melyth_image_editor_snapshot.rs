use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::image_editor::engine_request::RequestArgument;
use crate::image_editor::image_area_settings::WorkspaceStart;
use crate::image_editor::image_editor_controls::ImageEditorPress;
use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::image_editor::image_editor_shown::{
    AnimatedImageShown, GeneratedKindShown, GeneratedShown, HistogramShown, ImageDetails, ImageSourceShown,
    ImageViewsShown, MetadataShown, MultiViewShown, RenderSlotShown, RenderSlotsShown, ScopesShown, ShownSampledPixel,
    StereoFormatShown, TileShown, UvSculptShown, WaveformModeShown,
};
use crate::image_editor::image_editor_snapshot::{
    ImageEditorSnapshot, MaskLayerShown, MaskShown, ShownPicture, SnapshotRequest, UvMeshShown, UvSelectModeShown,
    UvStickyShown, UvToolsShown,
};
use crate::image_editor::image_menu_table::ImageMenuName;
use crate::image_editor::image_menus::ImageMenuRow;
use crate::image_editor::image_pictures::picture_id_of;
use crate::image_editor::node_gizmo_shown::{GizmoHandleShown, NodeGizmoShown};
use crate::mask_overlay::mask_canvas_reading::mask_canvas_shown;
use crate::popup::menu_list_spec::{MenuListSpec, MenuRow};
use crate::popup::popup_geometry::{PopupPlacement, SpecRect};
use crate::popup::popup_spec::{PopupContent, PopupSpec};
use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::viewport_popup::brush_popups_of;
use crate::viewport_chrome::viewport_popup_kind::IMAGE_PAINT_TILING;
use glam::Vec2;
use melyth_action_values::document::preferences::scope::ScopeWaveformMode;
use melyth_action_values::grease_pencil::image::data::GeneratedImageType;
use melyth_action_values::grease_pencil::image::data::ImageData;
use melyth_action_values::grease_pencil::image::data::ImageId;
use melyth_action_values::grease_pencil::image::data::ImageSource;
use melyth_action_values::grease_pencil::image::data::ImageType;
use melyth_action_values::grease_pencil::tool::PivotPoint;
use melyth_action_values::grease_pencil::tool::ProportionalFalloff;
use melyth_action_values::grease_pencil::tool::SnapBase;
use melyth_action_values::grease_pencil::tool::uv::UvSelectMode;
use melyth_action_values::grease_pencil::tool::uv::UvStickySelect;
use melyth_action_values::mask::point_queries::selected_points_median;
use melyth_action_values::node_editor::compositor_gizmo_drag::CompositorGizmoSurface;
use melyth_action_values::sculpt_paint::brush::common_choices::BrushImageBrushType;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_actions_core::uv::UvStretchKind;
use melyth_engine_session::compositor_gizmo_shown::CompositorGizmoView;
use melyth_engine_session::metadata_picture::MetadataPicture;
use melyth_engine_session::part_lists::NamedRows;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_engine_session::uv_layout::UvLayoutMesh;
use melyth_engine_session::uv_layout_request::LayoutRequest;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::names::shown_fields::ShownField;
use melyth_foundation::names::variant_names::named_variant;
use melyth_foundation::names::variant_names::variant_name;
use melyth_foundation::names::variant_names::variant_name_or_empty;
use melyth_foundation::raster::Histogram;
use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::layout_tree::CurvePoints;
use melyth_interface_draw::point_rect::PointRect;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;
use std::collections::HashMap;
use std::sync::LazyLock;

pub const TEXTURE_PAINT_TOOL_PANELS: &str = "tool.texture_paint";

pub const RENDERING_WORKSPACE: &str = "rendering";

pub const COMPOSITING_WORKSPACE: &str = "compositing";

pub const EMPTY_VIEWER_PIXELS: u32 = 256;

pub const PAINT_TOOLS: [(&str, &str); 6] =
    [("DRAW", "Brush"), ("SOFTEN", "Blur"), ("SMEAR", "Smear"), ("CLONE", "Clone"), ("FILL", "Fill"), ("MASK", "Mask")];

pub fn identifier_of<Choice: serde::Serialize>(choice: Choice) -> String {
    variant_name_or_empty(&choice)
}

pub fn select_mode_shown(mode: UvSelectMode) -> UvSelectModeShown {
    match mode {
        UvSelectMode::Vertex => UvSelectModeShown::Vertex,
        UvSelectMode::Edge => UvSelectModeShown::Edge,
        UvSelectMode::Face => UvSelectModeShown::Face,
    }
}

pub fn sticky_shown(sticky: UvStickySelect) -> UvStickyShown {
    match sticky {
        UvStickySelect::Disabled => UvStickyShown::Disabled,
        UvStickySelect::SharedLocation => UvStickyShown::SharedLocation,
        UvStickySelect::SharedVertex => UvStickyShown::SharedVertex,
    }
}

pub fn pivot_options() -> Vec<ChoiceOption> {
    PivotPoint::ALL
        .iter()
        .map(|point| ChoiceOption {
            identifier: identifier_of(*point),
            label: point.title().to_owned(),
            icon: Some(point.icon().to_owned()),
            tooltip: None,
            arrives: None,
        })
        .collect()
}

pub fn falloff_options() -> Vec<ChoiceOption> {
    ProportionalFalloff::ALL
        .iter()
        .map(|falloff| ChoiceOption {
            identifier: identifier_of(*falloff),
            label: falloff.title().to_owned(),
            icon: Some(falloff.icon().to_owned()),
            tooltip: None,
            arrives: None,
        })
        .collect()
}

pub fn snap_base_options() -> Vec<ChoiceOption> {
    SnapBase::ALL
        .iter()
        .map(|base| ChoiceOption {
            identifier: identifier_of(*base),
            label: base.title().to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

fn active_uv_maps(engine: &dyn SnapshotReads) -> NamedRows {
    engine
        .active_part()
        .and_then(|part| engine.part_lists(part).mesh_layers)
        .map(|layers| layers.uv_maps)
        .unwrap_or_default()
}

pub fn uv_tools_shown(engine: &dyn SnapshotReads, in_edit_mode: bool) -> UvToolsShown {
    let settings = engine.tool_settings();
    let uv = &settings.uv;
    let select_modes = engine.mode_facts().mesh_select_mode;
    let uv_maps = if in_edit_mode { active_uv_maps(engine) } else { NamedRows::default() };
    let active_uv_map = uv_maps.active.and_then(|index| uv_maps.names.get(index)).cloned();

    UvToolsShown {
        sync_select: uv.sync_select,
        select_mode: select_mode_shown(uv.select_mode),
        mesh_select_modes: [select_modes.vertex, select_modes.edge, select_modes.face],
        select_island: uv.select_island,
        sticky: sticky_shown(uv.sticky),
        use_snap: uv.use_snap,
        snap_increment: uv.snap_increment,
        snap_grid: uv.snap_grid,
        snap_vertex: uv.snap_vertex,
        pivot: identifier_of(settings.pivot_point),
        pivot_options: pivot_options(),
        proportional: settings.proportional_elements,
        proportional_falloff: identifier_of(settings.proportional_falloff),
        falloff_options: falloff_options(),
        uv_maps: uv_maps.names,
        active_uv_map,
        use_custom_region: uv.use_custom_region,
        custom_region: uv.custom_region,
        show_same_image: uv.show_same_image,
        snap_base: identifier_of(settings.snap_base),
        snap_base_options: snap_base_options(),
        snap_affects_move: settings.snap_affects_move,
        snap_affects_rotate: settings.snap_affects_rotate,
        snap_affects_scale: settings.snap_affects_scale,
        snap_rotation_increment_degrees: uv.snap_rotation_increment_degrees,
        snap_rotation_precision_degrees: uv.snap_rotation_precision_degrees,
        proportional_connected: settings.proportional_connected,
    }
}

pub fn empty_picture(
    engine: &dyn SnapshotReads,
    image: u64,
    display_aspect: [f32; 2],
) -> Option<(ShownPicture, bool, bool)> {
    let [width_pixels, height_pixels] = match engine.image(ImageId(image))?.image_type {
        ImageType::RenderResult => engine.rendered_size()?,
        ImageType::Compositing => [EMPTY_VIEWER_PIXELS; 2],
        _ => return None,
    };

    let picture = ShownPicture { image, width_pixels, height_pixels, display_aspect, has_pixels: false };

    Some((picture, true, true))
}

pub fn shown_picture(engine: &dyn SnapshotReads, image: u64) -> Option<(ShownPicture, bool, bool)> {
    let display_aspect = engine.image(ImageId(image))?.display_aspect;
    let Some(buffer) = engine.image_pixels(ImageId(image)) else {
        return empty_picture(engine, image, display_aspect);
    };

    let picture = ShownPicture {
        image,
        width_pixels: buffer.width,
        height_pixels: buffer.height,
        display_aspect,
        has_pixels: true,
    };

    Some((picture, buffer.is_float(), buffer.planes >= 32))
}

pub fn uv_mesh_of(mesh: UvLayoutMesh) -> UvMeshShown {
    let stretch = mesh.stretch_colours.unwrap_or_default();
    let edges = mesh.modified_edges.unwrap_or_default();

    UvMeshShown {
        object: mesh.object,
        corner_counts: mesh.corner_counts.into_iter().map(|count| u32::try_from(count).unwrap_or(u32::MAX)).collect(),
        uvs: mesh.uvs.as_chunks::<2>().0.to_vec(),
        corner_flags: mesh.corner_flags,
        face_selected: mesh.face_flags.into_iter().map(|flags| flags != 0).collect(),
        modified_edges: edges.as_chunks::<4>().0.to_vec(),
        stretch_colours: stretch.as_chunks::<3>().0.to_vec(),
    }
}

pub fn uv_layout_request(request: &SnapshotRequest, in_edit_mode: bool) -> Option<LayoutRequest> {
    let editing = request.is_uv_editor && in_edit_mode;
    if !request.wants_uv_layout || (in_edit_mode && !editing) {
        return None;
    }

    let stretch = request.stretch.filter(|_| editing);

    Some(LayoutRequest {
        image: if editing { request.shown_image } else { None },
        stretch: stretch.and_then(|wanted| named_variant::<UvStretchKind>(wanted.kind.identifier())),
        aspect: stretch.map_or(Vec2::ONE, |wanted| Vec2::from_array(wanted.aspect)),
        modified: editing && request.modified_edges,
    })
}

pub fn uv_meshes_of(engine: &dyn SnapshotReads, request: &SnapshotRequest, in_edit_mode: bool) -> Vec<UvMeshShown> {
    let Some(layout_request) = uv_layout_request(request, in_edit_mode) else { return Vec::new() };
    let Some(layout) = engine.uv_layout(&layout_request) else { return Vec::new() };

    layout.meshes.iter().cloned().map(uv_mesh_of).collect()
}

pub fn source_shown(source: ImageSource) -> ImageSourceShown {
    ImageSourceShown::from_identifier(&identifier_of(source)).unwrap_or_default()
}

pub fn generated_kind_shown(kind: GeneratedImageType) -> GeneratedKindShown {
    GeneratedKindShown::from_identifier(&identifier_of(kind)).unwrap_or(GeneratedKindShown::UvGrid)
}

pub fn animated_shown(engine: &dyn SnapshotReads, found: &ImageData) -> AnimatedImageShown {
    let settings = found.image_user;
    let movie = engine.image_movie_facts(found.id).unwrap_or_default();

    AnimatedImageShown {
        frame_duration: settings.frame_duration,
        frame_start: settings.frame_start,
        frame_offset: settings.frame_offset,
        uses_cyclic: settings.use_cyclic,
        uses_auto_refresh: settings.use_auto_refresh,
        uses_deinterlace: found.use_deinterlace,
        movie_frame_count: movie.frame_count.unwrap_or_default(),
        missing_driver: movie.missing_driver,
    }
}

pub fn image_details(
    engine: &dyn SnapshotReads,
    found: &ImageData,
    (is_float, has_alpha): (bool, bool),
    scene_uses_views: bool,
) -> ImageDetails {
    let generated = &found.generated;
    let animated = match found.is_animated() {
        true => animated_shown(engine, found),
        false => AnimatedImageShown::default(),
    };

    ImageDetails {
        source: source_shown(found.source),
        filepath: found.filepath.clone(),
        is_packed: !found.packed.is_empty(),
        is_dirty: found.dirty,
        generated: GeneratedShown {
            width_pixels: generated.width,
            height_pixels: generated.height,
            kind: generated_kind_shown(generated.kind),
            colour: generated.colour,
            is_float: generated.float,
        },
        colour_space: found.colour_space.clone(),
        alpha_mode: identifier_of(found.alpha_mode),
        uses_half_precision: found.use_half_precision,
        uses_view_as_render: found.use_view_as_render,
        seam_margin_pixels: found.seam_margin,
        is_float,
        has_alpha,
        tiles: found
            .tiles
            .iter()
            .map(|tile| TileShown {
                number: tile.number,
                label: tile.label.clone(),
                is_filled: tile.generated.is_some(),
            })
            .collect(),
        active_tile: found.active_tile,
        multiview: MultiViewShown {
            scene_uses_views,
            uses_multiview: found.use_multiview,
            views_format: identifier_of(found.views_format),
            stereo: StereoFormatShown {
                display_mode: identifier_of(found.stereo_3d_format.display.display_mode),
                anaglyph_type: identifier_of(found.stereo_3d_format.display.anaglyph_type),
                interlace_type: identifier_of(found.stereo_3d_format.display.interlace_type),
                uses_interlace_swap: found.stereo_3d_format.display.use_interlace_swap,
                uses_crosseyed: found.stereo_3d_format.display.use_sidebyside_crosseyed,
                uses_squeezed_frame: found.stereo_3d_format.use_squeezed_frame,
            },
        },
        animated,
    }
}

pub fn render_slots_shown(engine: &dyn SnapshotReads) -> RenderSlotsShown {
    let view = engine.render_slots_view();
    let metadata = view.metadata;
    let slots: Vec<RenderSlotShown> =
        view.slots.into_iter().map(|slot| RenderSlotShown { name: slot.name, is_rendered: slot.rendered }).collect();
    let last_rendered = slots.iter().any(|slot| slot.is_rendered).then_some(engine.last_rendered_slot());

    RenderSlotsShown {
        slots,
        active: view.active,
        last_rendered,
        passes: view.passes,
        shown_pass: view.shown_pass,
        views: view.views,
        shown_view: view.shown_view,
        is_stereo: view.is_stereo,
        shows_stereo: view.shows_stereo,
        metadata: MetadataShown {
            top_left: metadata.top_left,
            top_right: metadata.top_right,
            top_lines: metadata.top_lines,
            note: metadata.note,
            bottom_lines: metadata.bottom_lines,
            bottom_row: metadata.bottom_row,
        },
    }
}

pub fn image_metadata_shown(engine: &dyn SnapshotReads, image: ImageId) -> Vec<(String, String)> {
    let shows_render = engine.image(image).is_some_and(|found| found.image_type == ImageType::RenderResult);
    let picture = if shows_render { MetadataPicture::RenderResult } else { MetadataPicture::Image(image) };

    engine.picture_metadata(picture).to_vec()
}

pub fn image_views_shown(engine: &dyn SnapshotReads, image: u64) -> ImageViewsShown {
    let Some(views) = engine.image_views(ImageId(image)) else {
        return ImageViewsShown::default();
    };

    ImageViewsShown {
        views: views.views.clone(),
        view: views.view.clone(),
        is_stereo: views.is_stereo,
        shows_stereo: views.stereo_3d,
    }
}

pub fn uv_sculpt_shown(engine: &dyn SnapshotReads) -> UvSculptShown {
    let settings = engine.uv_sculpt_settings();

    let defaults = UvSculptShown::default();
    let mapping = &engine.paint_modes().uv_sculpt.curve_distance_falloff;

    UvSculptShown {
        size_pixels: f64::from(settings.size),
        strength: f64::from(settings.strength),
        falloff: variant_name(&settings.falloff).unwrap_or(defaults.falloff),
        locks_borders: settings.lock_borders,
        sculpts_all_islands: settings.all_islands,
        relax_method: variant_name(&settings.relax_method).unwrap_or(defaults.relax_method),
        falloff_curve: mapping
            .curves
            .iter()
            .map(|map| CurvePoints {
                points: map.points.iter().map(|point| [point.x, point.y]).collect(),
                selected: map.points.iter().map(|point| point.selected).collect(),
            })
            .collect(),
        falloff_view: [mapping.view.x_min, mapping.view.y_min, mapping.view.x_max, mapping.view.y_max],
    }
}

pub fn active_paint_tool(engine: &dyn SnapshotReads) -> Option<String> {
    static PAINT_TOOL_MAP: LazyLock<HashMap<&'static str, &'static str>> =
        LazyLock::new(|| PAINT_TOOLS.iter().copied().collect());

    let brush = engine.active_brush(PaintMode::TexturePaint)?;
    let kind = identifier_of(brush.common.image_brush_type);

    PAINT_TOOL_MAP.get(kind.as_str()).map(|title| (*title).to_owned())
}

pub fn sampled(engine: &dyn SnapshotReads, image: u64, pixel: [u32; 2], size: u32) -> Option<ShownSampledPixel> {
    let found = engine.image_sample(ImageId(image), pixel, size)?;

    Some(ShownSampledPixel {
        x: pixel[0],
        y: pixel[1],
        channels: found.channels as usize,
        bytes: found.bytes.map(|bytes| bytes.iter().map(|byte| u32::from(*byte)).collect()),
        floats: found.floats.map(|floats| floats.to_vec()),
        display: found.display,
        hsv: found.hsv,
        luminance: found.luminance,
    })
}

pub fn histogram_of(found: Histogram) -> HistogramShown {
    HistogramShown { red: found.red, green: found.green, blue: found.blue, alpha: found.alpha, luma: found.luma }
}

pub fn waveform_mode_stored(mode: WaveformModeShown) -> ScopeWaveformMode {
    match mode {
        WaveformModeShown::Luma => ScopeWaveformMode::Luma,
        WaveformModeShown::Rgb => ScopeWaveformMode::Rgb,
        WaveformModeShown::RgbParade => ScopeWaveformMode::RgbParade,
        WaveformModeShown::YccJpeg => ScopeWaveformMode::YccJpeg,
        WaveformModeShown::Ycc601 => ScopeWaveformMode::Ycc601,
        WaveformModeShown::Ycc709 => ScopeWaveformMode::Ycc709,
    }
}

pub fn scopes_of(engine: &dyn SnapshotReads, image: u64, request: &SnapshotRequest) -> Option<ScopesShown> {
    let wanted = request.scopes?;
    let resolution = (wanted.accuracy_percent, wanted.full_resolution);
    let scopes = engine.image_scopes(ImageId(image), resolution, waveform_mode_stored(wanted.waveform_mode))?;

    Some(ScopesShown {
        histogram: histogram_of(scopes.histogram),
        waveform: scopes.waveform,
        waveform_columns: scopes.waveform_columns,
        waveform_rows: scopes.waveform_rows,
        vectorscope: scopes.vectorscope,
        vectorscope_side: scopes.vectorscope_side,
    })
}

pub fn shown_line_histogram(engine: &dyn SnapshotReads, image: u64, line: [[f32; 2]; 2]) -> Option<HistogramShown> {
    engine.image_line_histogram(ImageId(image), line).map(histogram_of)
}

pub fn node_gizmo_of(engine: &dyn SnapshotReads, points_per_pixel: f32) -> Option<NodeGizmoShown> {
    let view =
        CompositorGizmoView { surface: CompositorGizmoSurface::ViewerImage, points_per_pixel, display_scale: 1.0 };
    let gizmo = engine.compositor_gizmo(None, view)?;
    let handles = gizmo
        .handles
        .iter()
        .map(|handle| GizmoHandleShown {
            handle: handle.handle,
            quad: handle.quad,
            centre: handle.center,
            radii: handle.radii,
        })
        .collect();

    Some(NodeGizmoShown {
        node: gizmo.node,
        kind: gizmo.kind.to_owned(),
        image_size: gizmo.image_size,
        outline: gizmo.cage.map(|cage| cage.outline),
        is_circle: gizmo.cage.is_some_and(|cage| cage.is_circle),
        rotate_handle: gizmo.cage.and_then(|cage| cage.rotate_handle),
        handles,
    })
}

pub fn mask_shown(engine: &dyn SnapshotReads, frame_size: Option<[u32; 2]>) -> MaskShown {
    let masks = engine.masks().into_iter().map(|mask| (mask.id.0, mask.name.clone())).collect();
    let canvas = mask_canvas_shown(engine, frame_size);
    let Some(mask) = engine.edited_mask() else {
        return MaskShown { masks, canvas, ..MaskShown::default() };
    };

    let active_layer = mask.active_layer_index.filter(|index| *index < mask.layers.len());
    let layer = active_layer.and_then(|index| mask.layers.get(index));

    MaskShown {
        masks,
        active: Some(mask.id.0),
        frame_start: mask.frame_start,
        frame_end: mask.frame_end,
        layers: mask
            .layers
            .iter()
            .map(|layer| MaskLayerShown { name: layer.name.clone(), alpha: layer.alpha, invert: layer.invert })
            .collect(),
        active_layer,
        selection_median: selected_points_median(mask).map(|median| median.to_array()),
        has_active_spline: layer.is_some_and(|layer| layer.active_spline.is_some()),
        has_active_point: layer.is_some_and(|layer| layer.active_point.is_some()),
        canvas,
    }
}

pub fn clones_from_image(engine: &dyn SnapshotReads) -> bool {
    let clones = engine
        .active_brush(PaintMode::TexturePaint)
        .is_some_and(|brush| brush.common.image_brush_type == BrushImageBrushType::Clone);

    clones && engine.paint_modes().image_paint_settings.clone_image.is_some_and(|id| engine.image(id).is_some())
}

pub fn paint_popovers() -> Vec<(String, String)> {
    brush_popups_of(ChromeMode::TexturePaint)
        .into_iter()
        .chain([IMAGE_PAINT_TILING])
        .map(|popup| (popup.panel_id.to_owned(), popup.title.to_owned()))
        .collect()
}

pub fn starting_image(engine: &dyn SnapshotReads, workspace_id: &str) -> Option<u64> {
    let image_type = match workspace_id {
        RENDERING_WORKSPACE => ImageType::RenderResult,
        COMPOSITING_WORKSPACE => ImageType::Compositing,
        _ => return None,
    };

    engine.images().into_iter().find(|image| image.image_type == image_type).map(|image| image.id.0)
}

pub fn start_image_editor_in_workspace(engine: &dyn SnapshotReads, region: &mut ImageEditorRegion, workspace_id: &str) {
    let editor = if region.is_uv_editor() { OtherEditor::Uv } else { OtherEditor::Image };
    let image = if region.is_uv_editor() { None } else { starting_image(engine, workspace_id) };

    region.start_in_workspace(&WorkspaceStart {
        workspace_id,
        shows_toolbar: editor.shows_toolbar_at_first(workspace_id),
        shows_tool_settings: editor.shows_tool_settings_at_first(workspace_id),
        shows_sidebar: editor.shows_sidebar_at_first(workspace_id),
        image,
    });
}

pub fn shown_field_of(argument: &RequestArgument) -> ShownField {
    match argument {
        RequestArgument::Flag(flag) => ShownField::Value(ShownValue::Flag(*flag)),
        RequestArgument::Number(number) => ShownField::Value(ShownValue::Real(*number)),
        RequestArgument::Whole(whole) => ShownField::Value(ShownValue::Whole(*whole)),
        RequestArgument::Text(text) => ShownField::Value(ShownValue::Text(text.clone())),
        RequestArgument::Numbers(numbers) => ShownField::Value(ShownValue::Reals(numbers.clone())),
    }
}

pub fn image_editor_pictures(
    engine: &dyn SnapshotReads,
    snapshot: &ImageEditorSnapshot,
) -> Vec<(PictureId, ImageId, &'static str)> {
    let Some(picture) = snapshot.picture.as_ref().filter(|picture| picture.has_pixels) else { return Vec::new() };
    if engine.image(ImageId(picture.image)).is_none() {
        return Vec::new();
    }

    let channels = snapshot.answered.channels;

    vec![(picture_id_of(picture.image, channels), ImageId(picture.image), channels.engine_name())]
}

pub fn menu_row_spec(row: &ImageMenuRow) -> MenuRow {
    let operation =
        row.item().map(|menu_item| ChoiceMenuOperation::Region(ImageEditorPress::MenuItem(menu_item).into()));

    MenuRow {
        key: row.key(),
        operation,
        label: row.label.clone(),
        enabled: row.enabled,
        checked: row.checked,
        starts_group: row.starts_group,
        arrives: row.arrives.clone(),
        icon: row.icon.clone(),
        submenu: row.children.iter().map(menu_row_spec).collect(),
        ..MenuRow::default()
    }
}

pub fn spec_rect(rect: PointRect) -> SpecRect {
    SpecRect { x: rect.x, y: rect.y, width: rect.width, height: rect.height }
}

pub fn image_editor_popup_spec(
    region: &ImageEditorRegion,
    asked: ImageMenuName,
    anchor: PointRect,
    confine: PointRect,
) -> Option<PopupSpec> {
    let menu = region.menu(asked)?;

    Some(PopupSpec {
        anchor: spec_rect(anchor),
        confine: spec_rect(confine),
        placement: PopupPlacement::BelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: true,
        content: PopupContent::MenuList(MenuListSpec {
            title: Some(menu.title.clone()),
            rows: menu.rows.iter().map(menu_row_spec).collect(),
            ..MenuListSpec::default()
        }),
    })
}
