use melyth_action_values::sequencer::strip::strip_drag::StripDrag;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use std::collections::HashMap;

use melyth_interface::media_editors::clip_panel_content::{add_clip_panel_content, clip_list_action, clip_panel_reads};
use melyth_interface::media_editors::clip_track_preview::{add_clip_frame_content, track_preview_pixels};
use melyth_interface::media_editors::media_area_settings::{
    MediaAreaFlag, MediaAreaSettings, changed_area_flag, changed_area_pivot, changed_area_row,
};
use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::media_editors::media_editor_snapshot::MediaContent;
use melyth_interface::media_editors::melyth_media_editors_poll_reads::{
    DEVELOPER_EXTRAS_READ, insert_media_poll_reads, insert_shown_reads,
};
use melyth_interface::media_editors::sequencer_panel_content::add_sequencer_panel_content;
use melyth_interface::media_editors::sequencer_time_actions::{sequencer_frame_action, sequencer_jump_action};
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::region::annotation_canvas::AnnotationCanvasShown;
use melyth_interface::region::annotation_panel::side_panel_annotation_content;
use melyth_interface::region::annotation_rows::annotation_poll_reads;
use melyth_interface::region::live_property::LiveProperty;
use melyth_interface::region::live_property_reading::live_property_of;
use melyth_interface::region::mask_panel_rows::{add_mask_panel_content, mask_panel_reads, parent_clip_property};
use melyth_interface::region::plane_track_image_rows::add_plane_track_image;
use melyth_interface::region::properties_press::template_operator_request;
use melyth_interface::region::strip_tab_reading::active_strip_of;
use melyth_interface::render_interface_region::retained_window::RetainedWindow;
use melyth_interface::screen::melyth_screen_refresh::editor_area_key;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::part_regions::media_part::MediaPartRegion;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_reply::AreaCommand;
use melyth_interface::screen::snapshot_read::SnapshotRead;

use crate::ffi_editor_snapshots::melyth_media_editors_snapshot::{
    apply_media_editor_operator, apply_media_widget_press, store_media_area_settings,
};
use crate::ffi_editor_snapshots::melyth_timeline_snapshot::apply_timeline_operation;
use crate::part_hosts::annotation_presses::media_annotation_subject;
use crate::part_hosts::mask_overlay_upload::upload_mask_overlay;
use crate::part_hosts::part_host::{
    AreaCommandRun, AreaRefresh, OperatorPress, PartHost, PictureRun, PropertySet, RefreshEnd, applied_property,
};
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::media_editors::clip_lens_reading::calibrated_annotation;
use melyth_interface::media_editors::melyth_media_editors_clip_content::{ClipPicturePixels, clip_picture_pixels};
use melyth_interface::media_editors::melyth_media_editors_preview_content::sequencer_preview_pixels;
use melyth_interface::media_editors::melyth_media_editors_sidebar::media_picture_metadata;
use melyth_interface::media_editors::melyth_media_editors_snapshot::{
    media_editor_snapshot, media_poll_facts_of, preview_region_shown,
};
use melyth_interface::screen::melyth_screen_tree::other_editor_of_media;
use melyth_interface_draw::draw_list::PictureId;

const PREVIEW_ANNOTATIONS_PATH: &str = "scene.sequence_editor.view.preview_overlay.show_annotation";

pub struct MediaPartHost;

fn shows_the_sequencer(area: &ScreenArea) -> bool {
    area.typed_region::<MediaPartRegion>().is_some_and(|media| media.kind == MediaEditorKind::Sequencer)
}

impl PartHost for MediaPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        let published = refresh.melyth.engine.published_snapshot();
        let revision = refresh.revision;
        let area_key = editor_area_key(&refresh.key.0, refresh.key.1);
        let developer = refresh.melyth.engine.session().viewport_preferences().show_developer_ui;

        if refresh.stale {
            if let Some(media) = area.typed_region::<MediaPartRegion>() {
                let shown = preview_region_shown(&*published, other_editor_of_media(media.kind));

                area.show_region(RegionType::Preview, shown);
            }

            let area_key = area_key.clone();

            area.read_snapshot_on_part(SnapshotRead::new("media_editor", published.clone(), move |engine, region| {
                let Some(media) = typed_part_mut::<MediaPartRegion>(region) else { return };

                let regions = media.region.snapshot().regions;
                let editor = other_editor_of_media(media.kind);

                if let Some(mut snapshot) = media_editor_snapshot(engine, editor, regions, &area_key) {
                    snapshot.cache_marks = std::mem::take(&mut snapshot.cache_marks).shown_to(developer);
                    media.region.adopt(snapshot);
                }
            }));
        }

        area.read_snapshot_on_part(SnapshotRead::new("media_editor_sidebar", published, move |engine, region| {
            let Some(part) = typed_part_mut::<MediaPartRegion>(region) else { return };

            let editor = other_editor_of_media(part.kind);
            let subject = media_annotation_subject(engine, part.kind, &area_key);
            let media = &mut part.region;

            let mut content = PropertiesContent {
                picture_metadata: media_picture_metadata(engine, part.kind),
                ..side_panel_annotation_content(engine, subject)
            };

            let shown_clip = engine.editors_movie_clip().filter(|_| part.kind == MediaEditorKind::Clip);

            if let Some(clip) = shown_clip {
                add_clip_panel_content(clip, &mut content);
                add_clip_frame_content(engine, clip, &mut content);
                add_plane_track_image(engine, clip, &mut content);
            }
            let shown_mask = engine.edited_mask().filter(|_| part.kind == MediaEditorKind::Clip);

            if let Some(mask) = shown_mask {
                add_mask_panel_content(mask, &mut content);
            }
            if part.kind == MediaEditorKind::Sequencer {
                add_sequencer_panel_content(active_strip_of(engine).map(|strip| strip.kind), &mut content);
            }

            let shows_annotations = match part.kind {
                MediaEditorKind::Clip => MediaAreaSettings::of(engine, &area_key).shows(MediaAreaFlag::ClipAnnotations),
                MediaEditorKind::Sequencer => {
                    live_property_of(engine, PREVIEW_ANNOTATIONS_PATH).value != ShownValue::Flag(false)
                }
            };

            let annotation = AnnotationCanvasShown::of(engine, subject).shown_if(shows_annotations);
            let clip_settings = MediaAreaSettings::of(engine, &area_key);

            media.adopt_annotation(calibrated_annotation(engine, &clip_settings, annotation));
            media.adopt_side_panel_content(&content);

            if !media.side_panels_need_values(revision) {
                return;
            }

            let settings = MediaAreaSettings::of(engine, &area_key);
            let mut live: HashMap<String, LiveProperty> = media
                .side_panel_property_paths()
                .map(|path| {
                    let shown = settings.row_at(path).unwrap_or_else(|| live_property_of(engine, path));

                    (path.clone(), shown)
                })
                .collect();

            insert_media_poll_reads(&mut live, &media_poll_facts_of(engine, editor, &settings));
            insert_shown_reads(&mut live, [(DEVELOPER_EXTRAS_READ, ShownValue::Flag(developer))]);
            insert_shown_reads(&mut live, annotation_poll_reads(engine, subject));
            if let Some(clip) = shown_clip {
                live.extend(clip_panel_reads(clip).map(|(path, shown)| {
                    (path, LiveProperty { value: shown, control: None, settable: false, arrives: None })
                }));
            }

            if let Some(mask) = shown_mask {
                insert_shown_reads(&mut live, mask_panel_reads(mask));
                live.extend(parent_clip_property(engine, mask));
            }

            media.adopt_side_panel_values(revision, live);
        }));

        RefreshEnd::ReadRevision
    }

    fn set_property(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        property: &PropertySet<'_>,
    ) -> Vec<AreaCommand> {
        if let Some(action) =
            sequencer_frame_action(property.path, property.value).filter(|_| shows_the_sequencer(area))
        {
            run.outcome.engine_changed |= run.melyth.engine.start_or_apply_action(action).is_ok();

            return Vec::new();
        }

        let area_key = editor_area_key(&run.key.0, run.key.1);
        let Some(changed) = changed_area_row(&area_key, property.path, property.value) else {
            return applied_property(run, property);
        };

        run.outcome.engine_changed |= store_media_area_settings(run.melyth, changed);
        run.melyth.note_unpublished_change();

        Vec::new()
    }

    fn run_operator(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        if let PressedOperation::MediaEditor(MediaEditorOperator::SetAreaFlag { flag, shown }) = press.operation {
            let changed = changed_area_flag(&editor_area_key(&run.key.0, run.key.1), *flag, *shown);
            let stored = store_media_area_settings(run.melyth, changed);

            run.melyth.note_unpublished_change();
            run.outcome.adopt_applied(stored, press.operation, press.area_id);

            return Vec::new();
        }

        if let PressedOperation::MediaEditor(MediaEditorOperator::SetClipPivot { pivot }) = press.operation {
            let stored = changed_area_pivot(&editor_area_key(&run.key.0, run.key.1), pivot)
                .is_some_and(|changed| store_media_area_settings(run.melyth, changed));

            run.melyth.note_unpublished_change();
            run.outcome.adopt_applied(stored, press.operation, press.area_id);

            return Vec::new();
        }

        if let PressedOperation::MediaEditor(MediaEditorOperator::PreviewHandles { frames }) = press.operation {
            show_dragged_handles(run, *frames);
            run.outcome.adopt_applied(true, press.operation, press.area_id);

            return Vec::new();
        }

        if let PressedOperation::Timeline(operation) = press.operation
            && let Some(action) = sequencer_jump_action(*operation).filter(|_| shows_the_sequencer(area))
        {
            let applied = run.melyth.engine.start_or_apply_action(action).is_ok();

            run.outcome.adopt_applied(applied, press.operation, press.area_id);

            return Vec::new();
        }

        applied_media_operator(run, press)
    }

    fn want_pictures(&self, area: &ScreenArea, pictures: &mut PictureRun<'_>) {
        let area_key = editor_area_key(&pictures.key.0, pictures.key.1);
        let Some(media) = area.typed_region::<MediaPartRegion>() else { return };

        if let MediaContent::Clip { clip: Some(canvas) } = &media.region.snapshot().content
            && let Some(overlay) = &canvas.mask.overlay
        {
            upload_mask_overlay(pictures.surface, overlay);
        }

        let engine = &mut pictures.melyth.engine;
        let surface = &mut *pictures.surface;

        match media.kind {
            MediaEditorKind::Clip => {
                let published = engine.published_snapshot();
                let look = MediaAreaSettings::of(&*published, &area_key).picture_look();

                if let Some(preview) = track_preview_pixels(&*published, |picture| is_uploaded(surface, picture)) {
                    upload_clip_picture(surface, &preview);
                }

                let MediaContent::Clip { clip: Some(canvas) } = &media.region.snapshot().content else { return };
                let shown =
                    clip_picture_pixels(&*published, look, &canvas.lens, |picture| is_uploaded(surface, picture));
                let Some(shown) = shown else { return };

                upload_clip_picture(surface, &shown);
            }
            MediaEditorKind::Sequencer => {
                for shown in sequencer_preview_pixels(&*engine.published_snapshot()) {
                    if surface.picture_revision(shown.picture) == Some(shown.revision) {
                        continue;
                    }

                    let uploaded =
                        surface.set_picture(shown.picture, &shown.rgba, shown.width_pixels, shown.height_pixels, true);

                    if uploaded.is_ok() {
                        surface.set_picture_revision(shown.picture, shown.revision);
                    }
                }
            }
        }
    }
}

fn show_dragged_handles(run: &mut AreaCommandRun<'_>, frames: Option<i64>) {
    let area_key = editor_area_key(&run.key.0, run.key.1);
    let published = run.melyth.engine.published_snapshot();
    let previews = MediaAreaSettings::of(&*published, &area_key).shows(MediaAreaFlag::TransformPreview);
    let drag = frames.filter(|_| previews).map(|frames| StripDrag::Handles { frames: frames as i32 });

    run.melyth.engine.preview_strip_drag(drag);
    run.melyth.note_unpublished_change();
}

fn is_uploaded(surface: &RetainedWindow, picture: PictureId) -> bool {
    surface.picture_revision(picture) == Some(picture.0)
}

fn upload_clip_picture(surface: &mut RetainedWindow, shown: &ClipPicturePixels) {
    let uploaded = surface.set_picture(shown.picture, &shown.rgba, shown.width_pixels, shown.height_pixels, false);

    if uploaded.is_ok() {
        surface.set_picture_revision(shown.picture, shown.revision);
    }
}

fn applied_clip_list_press(run: &mut AreaCommandRun<'_>, operation: &PressedOperation) -> bool {
    let action = clip_list_action(&*run.melyth.engine.published_snapshot(), operation);

    action.is_some_and(|action| run.melyth.engine.start_or_apply_action(action).is_ok())
}

fn applied_template_press(run: &mut AreaCommandRun<'_>, operation: &PressedOperation) -> bool {
    let action = template_operator_request(&*run.melyth.engine.published_snapshot(), operation);

    action.is_some_and(|action| run.melyth.engine.start_or_apply_action(action).is_ok())
}

pub fn applied_media_operator(run: &mut AreaCommandRun<'_>, press: &OperatorPress<'_>) -> Vec<AreaCommand> {
    let applied = match press.operation {
        PressedOperation::MediaEditor(operator) => apply_media_editor_operator(run.melyth, operator.clone()),
        PressedOperation::MediaWidget(widget) => apply_media_widget_press(run.melyth, widget),
        PressedOperation::Timeline(operation) => apply_timeline_operation(run.melyth, *operation),
        PressedOperation::ListRow(_) => applied_clip_list_press(run, press.operation),
        PressedOperation::Template { .. } => applied_template_press(run, press.operation),
        _ => false,
    };

    run.outcome.adopt_applied(applied, press.operation, press.area_id);

    Vec::new()
}
