use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::region::frame_clock::FrameClock;
use crate::region::property_press::property_action_of;
use crate::timeline::melyth_editor_cache_strips::{active_object_cache_strips, cache_display_in, stored_flag};
use crate::timeline::playback_state::active_keying_set_name;
use crate::timeline::scene_markers::{SceneMarkers, scene_markers_of};
use crate::timeline::timeline_operators::{KEYS_FROM_SELECTED_ONLY_PATH, TimelineOperation};
use crate::timeline::timeline_snapshot::{MarkedKey, TimelineSnapshot};
use crate::tree::changed_fields::changes_stay_within;
use melyth_action_values::animation_core_values::keying_targets::FrameJump;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_action_values::preference_values::timeline_settings::{
    LOCKS_TIME_KEY, ONLY_ERRORS_KEY, SHOWS_MARKERS_KEY, SHOWS_SECONDS_KEY,
};
use melyth_action_values::rigging::animation_area::animation_editor::AnimationEditor;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

pub fn shows_keys_from_selected_only(engine: &dyn SnapshotReads) -> bool {
    engine.scene_timing().is_none_or(|timing| timing.show_keys_from_selected_only)
}

pub fn marked_keys_of(engine: &dyn SnapshotReads, only_errors: bool) -> Vec<MarkedKey> {
    let mut marked: Vec<MarkedKey> = Vec::new();

    for owner in engine.timeline_owners() {
        let Some(animation) = engine.animation_data(owner) else { continue };
        let Some(slot) = animation
            .action
            .and_then(|action| engine.action(action))
            .zip(animation.slot)
            .and_then(|(action, handle)| action.slot(handle))
        else {
            continue;
        };

        let shown = slot.curves.iter().filter(|curve| !only_errors || curve.disabled);

        for key in shown.flat_map(|curve| curve.keys.iter()) {
            marked.push(MarkedKey { frame: key.point[0], selected: key.selected });
        }
    }

    marked.sort_by(|first, second| first.frame.total_cmp(&second.frame));
    marked.dedup_by(|later, kept| {
        let same_frame = later.frame == kept.frame;

        if same_frame {
            kept.selected |= later.selected;
        }

        same_frame
    });

    marked
}

pub fn shows_markers_in(preferences: Option<&AppWindowSnapshot>) -> bool {
    stored_flag(preferences, SHOWS_MARKERS_KEY, true)
}

pub fn timeline_snapshot(
    engine: &dyn SnapshotReads,
    area: &str,
    preferences: Option<&AppWindowSnapshot>,
) -> TimelineSnapshot {
    let Some(timing) = engine.scene_timing() else { return TimelineSnapshot::default() };

    let overlays = engine.animation_area().settings(area, AnimationEditor::DopeSheet);
    let keyframing = &engine.tool_settings().keyframing;
    let (frame_start, frame_end) = if timing.use_preview_range {
        (timing.preview_start, timing.preview_end)
    } else {
        (timing.frame_start, timing.frame_end)
    };
    let frames_per_second = if timing.fps_base > 0.0 { timing.fps as f32 / timing.fps_base } else { timing.fps as f32 };

    let shows_markers = shows_markers_in(preferences);

    TimelineSnapshot {
        clock: FrameClock::of_scene(engine, stored_flag(preferences, SHOWS_SECONDS_KEY, false)),
        locks_time: stored_flag(preferences, LOCKS_TIME_KEY, false),
        current_frame: timing.frame(),
        frame_start,
        frame_end,
        frames_per_second,
        playing: engine.is_playing(),
        auto_keying: keyframing.auto_keying,
        snap_playhead: keyframing.snap_playhead,
        keyframe_type: keyframing.keyframe_type,
        keying_set: active_keying_set_name(engine),
        use_preview_range: timing.use_preview_range,
        shows_overlays: overlays.shows_overlays,
        shows_scene_strip_range: overlays.shows_scene_strip_range,
        scene_strip_range: engine.scene_strip_frame_range(),
        shows_markers,
        shows_subframe: timing.show_subframe,
        shows_keys_from_selected_only: timing.show_keys_from_selected_only,
        key_frames: marked_keys_of(engine, stored_flag(preferences, ONLY_ERRORS_KEY, false)),
        markers: if shows_markers { scene_markers_of(engine, timing) } else { SceneMarkers::default() },
        view_range: None,
        cache_display: cache_display_in(preferences),
        cache_strips: active_object_cache_strips(engine),
    }
}

pub fn timeline_snapshot_patch(
    engine: &dyn SnapshotReads,
    previous: &TimelineSnapshot,
    changed: &[FieldKey],
) -> Option<TimelineSnapshot> {
    if !changes_stay_within(changed, &[DataField::Frame]) {
        return None;
    }

    let timing = engine.scene_timing()?;

    Some(TimelineSnapshot {
        current_frame: timing.frame(),
        playing: engine.is_playing(),
        scene_strip_range: engine.scene_strip_frame_range(),
        cache_strips: active_object_cache_strips(engine),
        ..previous.clone()
    })
}

pub fn frame_jump_of(operation: TimelineOperation) -> Option<FrameJump> {
    match operation {
        TimelineOperation::JumpToStart => Some(FrameJump::Start),
        TimelineOperation::JumpToEnd => Some(FrameJump::End),
        TimelineOperation::JumpToPreviousKey => Some(FrameJump::PreviousKeyframe),
        TimelineOperation::JumpToNextKey => Some(FrameJump::NextKeyframe),
        TimelineOperation::TimeJumpBackward => Some(FrameJump::TimeBackward),
        TimelineOperation::TimeJumpForward => Some(FrameJump::TimeForward),
        _ => None,
    }
}

pub fn timeline_action_of(engine: &dyn SnapshotReads, operation: TimelineOperation) -> Option<Action> {
    if matches!(operation, TimelineOperation::ToggleAutoKeying | TimelineOperation::ToggleSnapPlayhead) {
        let mut settings = engine.tool_settings().clone();
        let keyframing = &mut settings.keyframing;

        if operation == TimelineOperation::ToggleAutoKeying {
            keyframing.auto_keying = !keyframing.auto_keying;
        } else {
            keyframing.snap_playhead = !keyframing.snap_playhead;
        }

        return Some(Action::Data(DataAction::SetToolSettings { settings: Box::new(settings) }));
    }

    if matches!(operation, TimelineOperation::Play | TimelineOperation::PlayReverse) {
        let reverse = operation == TimelineOperation::PlayReverse;

        return Some(match engine.is_playing() {
            true => AnimationAction::EndPlayback { restore_frame: false }.into(),
            false => AnimationAction::StartPlayback { reverse }.into(),
        });
    }

    if operation == TimelineOperation::ToggleKeysFromSelectedOnly {
        let shown = ShownValue::Flag(!shows_keys_from_selected_only(engine));

        return property_action_of(engine, KEYS_FROM_SELECTED_ONLY_PATH, &shown, None);
    }

    let jump = frame_jump_of(operation)?;

    Some(AnimationAction::JumpFrame { jump }.into())
}
