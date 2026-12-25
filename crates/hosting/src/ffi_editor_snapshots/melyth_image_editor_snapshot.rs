use crate::ffi_host::melyth_engine::{HostedEngine, MelythEngine};
use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_tool_header_glue::live_header_rows;
use glam::Vec2;
use melyth_action_values::grease_pencil::image::data::ImageId;
use melyth_action_values::grease_pencil::image::data::ImageSource;
use melyth_action_values::grease_pencil::image::data::ImageType;
use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_engine_session::image_paint_step::{ImageEditorFrame, ImagePaintStep};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_foundation::names::shown_fields::ShownField;
use melyth_interface::image_editor::engine_request::{ImageEditorCommand, RequestArgument};
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_editor_shown::UvSculptShown;
use melyth_interface::image_editor::image_editor_snapshot::{
    ImageEditorSnapshot, ImageEntry, MaskShown, PaintHeaderRow, SnapshotRequest,
};
use melyth_interface::image_editor::melyth_image_editor_snapshot::{
    COMPOSITING_WORKSPACE, RENDERING_WORKSPACE, TEXTURE_PAINT_TOOL_PANELS, active_paint_tool, clones_from_image,
    image_details, image_metadata_shown, image_views_shown, mask_shown, node_gizmo_of, paint_popovers,
    render_slots_shown, sampled, scopes_of, shown_field_of, shown_line_histogram, shown_picture, uv_layout_request,
    uv_meshes_of, uv_sculpt_shown, uv_tools_shown,
};
use melyth_interface::image_editor::tool_panels::TOOL_PANELS_TAB;
use melyth_interface::region::annotation_panel::annotation_panel_shown;
use melyth_interface::region::annotation_rows::AnnotationSubject;
use melyth_interface::region::live_property_reading::live_property_of;
use melyth_interface::text_editors::info_log::{InfoLog, InfoReportKind};
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;

const IMAGE_SPACE: &str = "IMAGE_EDITOR";
const EMPTY_FRAME_PIXELS: [u32; 2] = [256, 256];

pub fn prepare_image_editor_reads(engine: &mut HostedEngine, request: &SnapshotRequest) {
    let in_edit_mode = !engine.published_snapshot().edited_parts().is_empty();
    let image = request.shown_image.map(ImageId);

    engine.prepare_image_reads(image, uv_layout_request(request, in_edit_mode));
}

pub fn ensure_workspace_image(engine: &mut HostedEngine, workspace_id: &str) -> Result<(), EngineSessionError> {
    match workspace_id {
        RENDERING_WORKSPACE => engine.ensure_render_result_image(),
        COMPOSITING_WORKSPACE => engine.ensure_viewer_node_image(),
        _ => Ok(()),
    }
}

fn applied_action(engine: &mut HostedEngine, info_log: &mut InfoLog, action: Action) -> bool {
    let Ok(performed) = engine.start_or_apply_action(action) else { return false };

    for report in performed.iter().flat_map(|performed| performed.reports()) {
        info_log.record(InfoReportKind::of_level(report.level), &report.message);
    }

    true
}

fn apply_tool_setting(engine: &mut HostedEngine, path: &str, setting: &RequestArgument) -> bool {
    let ShownField::Value(shown) = shown_field_of(setting) else { return false };

    let mut changed = engine.published_snapshot().tool_settings().clone();

    if !changed.set_field(path, &shown) {
        return false;
    }

    let action = Action::Data(DataAction::SetToolSettings { settings: Box::new(changed) });

    engine.start_or_apply_action(action).is_ok()
}

pub fn apply_image_editor_typed(
    melyth: &mut MelythEngine,
    info_log: &mut InfoLog,
    command: ImageEditorCommand,
) -> bool {
    let engine = &mut melyth.engine;

    match command {
        ImageEditorCommand::Apply(action) => applied_action(engine, info_log, *action),
        ImageEditorCommand::SetToolSetting { field, setting } => {
            apply_tool_setting(engine, field.reflect_path(), &setting)
        }
        ImageEditorCommand::PaintBegin { frame, point_pixels, pressure, inverted, gesture } => {
            let frame = ImageEditorFrame {
                image: frame.image,
                region_size: Vec2::from(frame.region_size_pixels),
                image_origin: Vec2::from(frame.image_origin_pixels),
                pixels_per_texel: frame.pixels_per_texel,
            };
            let point_pixels = Vec2::from(point_pixels);

            engine.paint_image(ImagePaintStep::Begin { frame, point_pixels, pressure, inverted, gesture })
        }
        ImageEditorCommand::PaintMove { point_pixels, pressure, gesture } => {
            engine.paint_image(ImagePaintStep::Move { point_pixels: Vec2::from(point_pixels), pressure, gesture })
        }
        ImageEditorCommand::PaintEnd { point_pixels, gesture } => {
            engine.paint_image(ImagePaintStep::End { point_pixels: Vec2::from(point_pixels), gesture })
        }
    }
}

pub fn refresh_image_editor_tool_panels(engine: &dyn SnapshotReads, region: &mut ImageEditorRegion, revision: u64) {
    let Some(panels) = region.tool_panels_mut() else { return };

    let part = engine.active_part();
    let mut content =
        crate::interface_region_content::melyth_region_properties::melyth_region_content::properties_content_of(
            engine, part, None,
        );

    content.tables.retain(|(tab, _)| tab != TOOL_PANELS_TAB);
    content.tables.push((TOOL_PANELS_TAB.to_owned(), TEXTURE_PAINT_TOOL_PANELS.to_owned()));
    panels.adopt_content(&content);

    if panels.needs_values(revision) {
        let live = panels.property_paths().iter().map(|path| (path.clone(), live_property_of(engine, path))).collect();
        panels.adopt_values(revision, live);
    }
}

fn paint_header_of(engine: &dyn SnapshotReads) -> Vec<PaintHeaderRow> {
    live_header_rows(engine, ChromeMode::TexturePaint, &[])
        .into_iter()
        .map(|(row, shown)| PaintHeaderRow {
            path: row.path,
            label: row.label,
            value: shown,
            control: row.control,
            icon: row.icon,
        })
        .collect()
}

pub fn image_editor_tool_patch(
    engine: &dyn SnapshotReads,
    previous: &ImageEditorSnapshot,
    request: SnapshotRequest,
) -> Option<ImageEditorSnapshot> {
    let in_edit_mode = !engine.edited_parts().is_empty();

    if previous.answered != request || previous.in_edit_mode != in_edit_mode {
        return None;
    }

    let paints = request.in_paint_mode;
    let mut next = previous.clone();

    next.uv_tools = uv_tools_shown(engine, in_edit_mode);
    next.uv_meshes = uv_meshes_of(engine, &request, in_edit_mode);
    next.uv_sculpt = if in_edit_mode { uv_sculpt_shown(engine) } else { UvSculptShown::default() };
    next.active_paint_tool = paints.then(|| active_paint_tool(engine)).flatten();
    next.paint_header = if paints { paint_header_of(engine) } else { Vec::new() };
    next.clones_from_image = paints && clones_from_image(engine);

    Some(next)
}

pub fn image_editor_snapshot(engine: &dyn SnapshotReads, area: &str, request: SnapshotRequest) -> ImageEditorSnapshot {
    let in_edit_mode = !engine.edited_parts().is_empty();
    let in_texture_paint = engine.mode_facts().mode == ObjectMode::TexturePaint;
    let images = engine
        .images()
        .into_iter()
        .map(|image| ImageEntry {
            id: image.id.0,
            name: image.name.clone(),
            is_dirty: image.dirty,
            is_render_result: image.image_type == ImageType::RenderResult,
            is_viewer: image.source == ImageSource::Viewer,
        })
        .collect();
    let active_texture_image = engine.active_texture_image().map(|image| image.0);
    let shown = request.shown_image.and_then(|image| shown_picture(engine, image));
    let scene_uses_views = engine.renders_several_views();
    let details = request.shown_image.and_then(|image| {
        let found = engine.image(ImageId(image))?;
        let (is_float, has_alpha) =
            shown.as_ref().map_or((false, true), |(_, is_float, has_alpha)| (*is_float, *has_alpha));

        Some(image_details(engine, found, (is_float, has_alpha), scene_uses_views))
    });
    let picture = shown.map(|(picture, _, _)| picture);
    let uv_tools = uv_tools_shown(engine, in_edit_mode);
    let uv_meshes = uv_meshes_of(engine, &request, in_edit_mode);
    let paints = request.in_paint_mode;
    let image = picture.as_ref().map(|found| found.image);
    let mask_frame = request
        .edits_masks
        .then(|| picture.as_ref().map_or(EMPTY_FRAME_PIXELS, |found| [found.width_pixels, found.height_pixels]));
    let views = image.map(|image| image_views_shown(engine, image)).unwrap_or_default();
    let sample =
        image.zip(request.sample_pixel).and_then(|(image, pixel)| sampled(engine, image, pixel, request.sample_size));
    let scopes = image.and_then(|image| scopes_of(engine, image, &request));
    let sample_line_histogram =
        image.zip(request.sample_line).and_then(|(image, line)| shown_line_histogram(engine, image, line));

    ImageEditorSnapshot {
        is_uv_editor: request.is_uv_editor,
        in_edit_mode,
        in_texture_paint,
        images,
        active_texture_image,
        picture,
        uv_tools,
        uv_meshes,
        details,
        views,
        render_slots: render_slots_shown(engine),
        render_size: engine.render_resolution(),
        picture_metadata: request
            .shown_image
            .map(|image| image_metadata_shown(engine, ImageId(image)))
            .unwrap_or_default(),
        colour_spaces: engine.image_colour_spaces(),
        uv_sculpt: if in_edit_mode { uv_sculpt_shown(engine) } else { UvSculptShown::default() },
        active_paint_tool: paints.then(|| active_paint_tool(engine)).flatten(),
        paint_header: if paints { paint_header_of(engine) } else { Vec::new() },
        clones_from_image: paints && clones_from_image(engine),
        paint_popovers: if paints { paint_popovers() } else { Vec::new() },
        sample,
        scopes,
        sample_line_histogram,
        node_gizmo: request
            .node_gizmo_points_per_pixel
            .and_then(|points_per_pixel| node_gizmo_of(engine, points_per_pixel)),
        holds_other_areas_during_drag: !engine.updates_in_real_time(area),
        mask: if request.is_uv_editor { MaskShown::default() } else { mask_shown(engine, mask_frame) },
        annotation: annotation_panel_shown(engine, request.shown_image.map(AnnotationSubject::Image), IMAGE_SPACE),
        answered: request,
    }
}
