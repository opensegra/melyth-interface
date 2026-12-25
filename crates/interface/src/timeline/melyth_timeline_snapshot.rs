use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::region::property_press::property_action_of;
use crate::timeline::melyth_editor_cache_strips::{active_object_cache_strips, cache_display_in};
use crate::timeline::timeline_operators::{KEYS_FROM_SELECTED_ONLY_PATH, TimelineOperation};
use crate::timeline::timeline_snapshot::{MarkedKey, TimelineSnapshot};
use crate::tree::changed_fields::changes_stay_within;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_actions::data::DataAction;
use melyth_action_values::animation_core_values::keying_targets::FrameJump;
use melyth_actions::actions_animation::AnimationAction;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_actions::operator_ids::Action;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_rigging_core::action_values_preferences_tools_requests::timeline_settings::SHOWS_MARKERS_KEY;

pub fn shows_keys_from_selected_only(engine: &EngineSnapshot) -> bool {
    let project = engine.project();

    project.scenes().get(project.active_scene_index()).is_none_or(|scene| scene.timing.show_keys_from_selected_only)
}

pub fn timeline_owners(engine: &EngineSnapshot) -> Vec<AnimatedOwner> {
    let project = engine.project();
    let listed: Vec<PartId> = if shows_keys_from_selected_only(engine) {
        project.selected_parts().clone()
    } else {
        project.parts().iter().map(|part| part.id).collect()
    };
    let mut owners: Vec<AnimatedOwner> = project
        .scenes()
        .get(project.active_scene_index())
        .map(|scene| AnimatedOwner::Scene(scene.id))
        .into_iter()
        .collect();

    for part in &listed {
        for owner in [Some(AnimatedOwner::Object(*part)), project.data_owner_of(*part)].into_iter().flatten() {
            if !owners.contains(&owner) {
                owners.push(owner);
            }
        }
    }

    owners
}

pub fn marked_keys_of(engine: &EngineSnapshot) -> Vec<MarkedKey> {
    let project = engine.project();
    let mut marked: Vec<MarkedKey> = Vec::new();

    for owner in timeline_owners(engine) {
        let Some(animation) = project.anim_data_of(owner) else { continue };
        let Some(slot) = animation
            .action
            .and_then(|action| project.action(action))
            .zip(animation.slot)
            .and_then(|(action, handle)| action.slot(handle))
        else {
            continue;
        };

        for key in slot.curves.iter().flat_map(|curve| curve.keys.iter()) {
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
    crate::timeline::melyth_editor_cache_strips::stored_flag(preferences, SHOWS_MARKERS_KEY, true)
}

pub fn timeline_snapshot(engine: &EngineSnapshot, preferences: Option<&AppWindowSnapshot>) -> TimelineSnapshot {
    let project = engine.project();
    let Some(scene) = project.scenes().get(project.active_scene_index()) else { return TimelineSnapshot::default() };

    let timing = &scene.timing;
    let (frame_start, frame_end) = if timing.use_preview_range {
        (timing.preview_start, timing.preview_end)
    } else {
        (timing.frame_start, timing.frame_end)
    };
    let frames_per_second = if timing.fps_base > 0.0 { timing.fps as f32 / timing.fps_base } else { timing.fps as f32 };

    TimelineSnapshot {
        current_frame: timing.frame(),
        frame_start,
        frame_end,
        frames_per_second,
        playing: engine.tools().playback_start.is_some(),
        auto_keying: project.tool_settings().keyframing.auto_keying,
        snap_playhead: project.tool_settings().keyframing.snap_playhead,
        use_preview_range: timing.use_preview_range,
        shows_markers: shows_markers_in(preferences),
        shows_subframe: timing.show_subframe,
        shows_keys_from_selected_only: timing.show_keys_from_selected_only,
        key_frames: marked_keys_of(engine),
        view_range: None,
        cache_display: cache_display_in(preferences),
        cache_strips: active_object_cache_strips(engine),
    }
}

pub fn timeline_snapshot_patch(
    engine: &EngineSnapshot,
    previous: &TimelineSnapshot,
    changed: &[FieldKey],
) -> Option<TimelineSnapshot> {
    if !changes_stay_within(changed, &[DataField::Frame]) {
        return None;
    }

    let project = engine.project();
    let scene = project.scenes().get(project.active_scene_index())?;

    Some(TimelineSnapshot {
        current_frame: scene.timing.frame(),
        playing: engine.tools().playback_start.is_some(),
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

pub fn timeline_action_of(engine: &EngineSnapshot, operation: TimelineOperation) -> Option<Action> {
    if matches!(operation, TimelineOperation::ToggleAutoKeying | TimelineOperation::ToggleSnapPlayhead) {
        let mut settings = engine.project().tool_settings().clone();
        let keyframing = &mut settings.keyframing;

        if operation == TimelineOperation::ToggleAutoKeying {
            keyframing.auto_keying = !keyframing.auto_keying;
        } else {
            keyframing.snap_playhead = !keyframing.snap_playhead;
        }

        return Some(Action::Data(DataAction::SetToolSettings { settings: Box::new(settings) }));
    }

    if operation == TimelineOperation::ToggleKeysFromSelectedOnly {
        let shown = ShownValue::Flag(!shows_keys_from_selected_only(engine));

        return property_action_of(engine, KEYS_FROM_SELECTED_ONLY_PATH, &shown, None);
    }

    let jump = frame_jump_of(operation)?;

    Some(AnimationAction::JumpFrame { jump }.into())
}
