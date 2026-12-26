use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::timeline::melyth_timeline_snapshot::timeline_action_of;
use melyth_interface::timeline::timeline_operators::TimelineOperation;

pub fn apply_timeline_operation(melyth: &mut MelythEngine, operation: TimelineOperation) -> bool {
    let Some(action) = timeline_action_of(&*melyth.engine.published_snapshot(), operation) else { return false };

    if melyth.engine.start_or_apply_action(action).is_err() {
        return false;
    }

    if matches!(operation, TimelineOperation::Play | TimelineOperation::PlayReverse) {
        note_playback_toggled(melyth, operation == TimelineOperation::PlayReverse);
    }

    true
}

fn note_playback_toggled(melyth: &mut MelythEngine, reverse: bool) {
    if melyth.engine.published_snapshot().is_playing() {
        melyth.playback.start(reverse);
    } else {
        melyth.playback.follow_engine(false);
    }

    melyth.note_unpublished_change();
}
