use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_actions::actions_animation::AnimationAction;
use melyth_engine_session::snapshot_reads::SnapshotReads;

pub fn advanced_playback(melyth: &mut MelythEngine, elapsed_seconds: f32) -> bool {
    let snapshot = melyth.engine.published_snapshot();

    melyth.playback.follow_engine(snapshot.is_playing());

    let evaluating = melyth.engine.evaluation_pending();
    let Some(step) =
        snapshot.scene_timing().and_then(|timing| melyth.playback.step_due(elapsed_seconds, timing, evaluating))
    else {
        return false;
    };

    let stepped = AnimationAction::StepPlayback { reverse: step.reverse, frames: step.frames };
    let ended = step.stops.then_some(AnimationAction::EndPlayback { restore_frame: false });

    for action in std::iter::once(stepped).chain(ended) {
        if melyth.engine.apply_action(action.into()).is_err() {
            return false;
        }
    }

    melyth.delivered_published_keys();

    true
}
