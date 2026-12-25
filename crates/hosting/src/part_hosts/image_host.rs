use melyth_action_values::grease_pencil::image::data::ImageId;
use melyth_action_values::operator_connection::OperatorId;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_reads::changes_patch_tool_pieces_only;
use melyth_interface::popup::popup_identity::PopupIdentity;
use melyth_interface::popup::popup_spec::PopupSpec;
use melyth_interface::region::image_paint_requests::{image_paint_press_request, image_paint_property_request};
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_reply::AreaCommand;
use melyth_interface::screen::snapshot_read::SnapshotRead;
use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::point_rect::PointRect;

use crate::ffi_editor_snapshots::melyth_image_editor_snapshot::{
    apply_image_editor_typed, ensure_workspace_image, image_editor_snapshot, image_editor_tool_patch,
    prepare_image_editor_reads, refresh_image_editor_tool_panels,
};
use crate::interface_region_content::property_apply::applied_action;
use crate::part_hosts::mask_overlay_upload::upload_mask_overlay;
use crate::part_hosts::part_host::{
    AreaCommandRun, AreaRefresh, OperatorPress, PartHost, PictureRun, PropertySet, RefreshEnd, applied_property,
};
use melyth_engine_session::picture_source::PictureSource;
use melyth_interface::image_editor::melyth_image_editor_snapshot::image_editor_pictures;
use melyth_interface::image_editor::melyth_image_editor_snapshot::image_editor_popup_spec;
use melyth_interface::image_editor::melyth_image_editor_snapshot::start_image_editor_in_workspace;
use melyth_interface::screen::melyth_screen_refresh::editor_area_key;

fn applied_paint_panel_press(
    area: &mut ScreenArea,
    run: &mut AreaCommandRun<'_>,
    operation: &PressedOperation,
) -> bool {
    let Some(region) = area.typed_region_mut::<ImageEditorRegion>() else { return false };
    if !region.shows_tool_panels() {
        return false;
    }

    let published = run.melyth.engine.published_snapshot();
    let asked = image_paint_press_request(&*published, region.tool_panels.content(), operation);

    asked.is_some_and(|action| run.melyth.engine.start_or_apply_action(action).is_ok())
}

pub struct ImagePartHost;

impl PartHost for ImagePartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        let Some(region) = area.typed_region_mut::<ImageEditorRegion>() else { return RefreshEnd::ReadRevision };

        let (key, hosts) = (refresh.key, &mut *refresh.hosts);
        let engine = &mut refresh.melyth.engine;
        let revision = refresh.revision;

        if region.wants_workspace_start() {
            let _ = ensure_workspace_image(engine, &key.0);

            start_image_editor_in_workspace(&*engine.published_snapshot(), region, &key.0);
        }

        let area_key = editor_area_key(&key.0, key.1);

        region.set_area_key(&area_key);

        let asked = hosts.shown_images.remove(key).or(hosts.unpinned_image.filter(|_| !region.settings().is_pinned));

        if let Some(image) = asked {
            region.show_image(Some(image));
        }

        let needs_whole_snapshot = region.wants_snapshot() || asked.is_some();
        let patches_tool_pieces = refresh.stale
            && !needs_whole_snapshot
            && !refresh.first_read
            && region
                .values_read_through()
                .and_then(|through| refresh.melyth.shown_changes.keys_since(through))
                .as_deref()
                .is_some_and(changes_patch_tool_pieces_only);
        let reads_snapshot = refresh.stale || needs_whole_snapshot;

        if reads_snapshot {
            prepare_image_editor_reads(engine, &region.snapshot_request());
        }

        let published = engine.published_snapshot();

        if reads_snapshot {
            area.read_snapshot_on_part(SnapshotRead::new("image_editor", published.clone(), move |engine, region| {
                let Some(region) = typed_part_mut::<ImageEditorRegion>(region) else { return };

                let request = region.snapshot_request();
                let patched =
                    patches_tool_pieces.then(|| image_editor_tool_patch(engine, region.snapshot(), request)).flatten();

                region.adopt(patched.unwrap_or_else(|| image_editor_snapshot(engine, &area_key, request)));
                region.note_values_read_through(revision);
            }));
        }

        area.read_snapshot_on_part(SnapshotRead::new("image_tool_panels", published, move |engine, region| {
            let Some(region) = typed_part_mut::<ImageEditorRegion>(region) else { return };

            refresh_image_editor_tool_panels(engine, region, revision);
        }));

        RefreshEnd::ReadRevision
    }

    fn popup_spec(
        &self,
        _engine: &dyn SnapshotReads,
        area: &ScreenArea,
        popup: &PopupIdentity,
        anchor: PointRect,
        bounds: PointRect,
    ) -> Option<PopupSpec> {
        let PopupIdentity::ImageMenu(menu) = popup else { return None };

        let region = area.typed_region::<ImageEditorRegion>()?;

        image_editor_popup_spec(region, *menu, anchor, bounds)
    }

    fn set_property(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        property: &PropertySet<'_>,
    ) -> Vec<AreaCommand> {
        let paints = area.typed_region::<ImageEditorRegion>().is_some_and(ImageEditorRegion::shows_tool_panels);
        let asked = paints
            .then(|| {
                let published = run.melyth.engine.published_snapshot();

                image_paint_property_request(&*published, property.path, property.value, property.gesture)
            })
            .flatten();
        let Some(action) = asked else { return applied_property(run, property) };

        run.outcome.engine_changed |= applied_action(run.melyth, action);

        Vec::new()
    }

    fn run_operator(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        if let PressedOperation::Operator { operator: OperatorId::IMAGE_NEW, choice } = press.operation
            && choice.is_empty()
            && let Some(region) = area.typed_region_mut::<ImageEditorRegion>()
        {
            region.show_new_image_dialog();

            return Vec::new();
        }

        let applied = match press.operation {
            PressedOperation::ImageEditor(command) => {
                apply_image_editor_typed(run.melyth, &mut run.hosts.info_log, command.clone())
            }
            operation => applied_paint_panel_press(area, run, operation),
        };

        run.outcome.adopt_applied(applied, press.operation, press.area_id);

        Vec::new()
    }

    fn want_pictures(&self, area: &ScreenArea, pictures: &mut PictureRun<'_>) {
        let Some(region) = area.typed_region::<ImageEditorRegion>() else { return };

        let snapshot = pictures.melyth.engine.published_snapshot();
        let melyth = &*pictures.melyth;
        let surface = &mut *pictures.surface;
        let shows_render_result = region.snapshot().shows_render_result();

        pictures.wanted.extend(image_editor_pictures(&*snapshot, region.snapshot()).into_iter().map(
            |(picture, image, channels): (PictureId, ImageId, &str)| match shows_render_result {
                true => (picture, PictureSource::RenderResult),
                false => (picture, PictureSource::Image(image, channels.to_owned())),
            },
        ));

        if let Some(overlay) = region.mask_overlay() {
            upload_mask_overlay(surface, overlay);
        }

        for generated in region.generated_pictures() {
            if surface.picture_revision(generated.id) == Some(melyth.shown_changes.latest()) {
                continue;
            }

            let has_alpha = generated.rgba.as_chunks::<4>().0.iter().any(|texel| texel[3] < u8::MAX);
            let width = generated.width_pixels;
            let height = generated.height_pixels;

            if surface.set_picture(generated.id, &generated.rgba, width, height, has_alpha).is_ok() {
                surface.set_picture_revision(generated.id, melyth.shown_changes.latest());
            }
        }
    }
}
