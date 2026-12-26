use melyth_action_values::document::keyframe::KeyframeType;
use melyth_action_values::rigging::driver::keying_set::ActiveKeyingSet;
use melyth_engine_session::snapshot_reads::SnapshotReads;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlaybackState {
    pub playing: bool,
    pub auto_keying: bool,
    pub snap_playhead: bool,
    pub shows_subframe: bool,
    pub keyframe_type: KeyframeType,
    pub keying_set: Option<String>,
}

pub fn active_keying_set_name(engine: &dyn SnapshotReads) -> Option<String> {
    let timing = engine.scene_timing()?;

    match timing.active_keying_set {
        ActiveKeyingSet::None => None,
        ActiveKeyingSet::Scene(index) => timing.keying_sets.get(index).map(|set| set.name.clone()),
        ActiveKeyingSet::BuiltIn(built_in) => Some(built_in.title().to_owned()),
    }
}

pub fn playback_state_of(engine: &dyn SnapshotReads) -> PlaybackState {
    let keyframing = &engine.tool_settings().keyframing;

    PlaybackState {
        playing: engine.is_playing(),
        auto_keying: keyframing.auto_keying,
        snap_playhead: keyframing.snap_playhead,
        shows_subframe: engine.scene_timing().is_some_and(|timing| timing.show_subframe),
        keyframe_type: keyframing.keyframe_type,
        keying_set: active_keying_set_name(engine),
    }
}
