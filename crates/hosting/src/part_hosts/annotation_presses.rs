use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;
use melyth_interface::region::annotation_rows::{AnnotationSubject, annotation_press_action};
use melyth_interface::screen::part_regions::media_part::MediaPartRegion;
use melyth_interface::screen::screen_area::ScreenArea;

use crate::part_hosts::part_host::AreaCommandRun;

pub fn media_annotation_subject(engine: &dyn SnapshotReads, kind: MediaEditorKind) -> Option<AnnotationSubject> {
    match kind {
        MediaEditorKind::Clip => engine.editors_movie_clip().map(|clip| AnnotationSubject::Clip(clip.id.0)),
        MediaEditorKind::Sequencer => Some(AnnotationSubject::Scene),
    }
}

fn annotation_subject_of(area: &ScreenArea, engine: &dyn SnapshotReads) -> Option<AnnotationSubject> {
    if let Some(media) = area.typed_region::<MediaPartRegion>() {
        return media_annotation_subject(engine, media.kind);
    }

    let image = area.typed_region::<ImageEditorRegion>()?.snapshot().answered.shown_image?;

    Some(AnnotationSubject::Image(image))
}

pub fn applied_annotation_press(area: &ScreenArea, run: &mut AreaCommandRun<'_>, operation: &PressedOperation) -> bool {
    let engine = run.melyth.engine.published_snapshot();

    let Some(action) =
        annotation_subject_of(area, &*engine).and_then(|subject| annotation_press_action(&*engine, subject, operation))
    else {
        return false;
    };

    run.outcome.engine_changed |= run.melyth.engine.start_or_apply_action(action).is_ok();

    true
}
