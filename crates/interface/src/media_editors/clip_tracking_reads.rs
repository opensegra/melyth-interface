use std::collections::HashMap;

use melyth_action_values::tracking::tracker::{CleanAction, TrackingSettings};
use melyth_action_values::video_editing::tracking::movie_tracking::MovieTracking;
use melyth_action_values::video_editing::tracking_tracker_movie_clip_object::TrackingObject;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

use crate::region::live_property::LiveProperty;

fn flag(on: bool) -> ShownValue {
    ShownValue::Flag(on)
}

fn whole(count: i32) -> ShownValue {
    ShownValue::Whole(i64::from(count))
}

fn real(amount: f32) -> ShownValue {
    ShownValue::Real(f64::from(amount))
}

fn choice(identifier: &str) -> ShownValue {
    ShownValue::Choice(identifier.to_owned())
}

fn clean_action_identifier(action: CleanAction) -> &'static str {
    match action {
        CleanAction::Select => "SELECT",
        CleanAction::DeleteTrack => "DELETE_TRACK",
        CleanAction::DeleteSegments => "DELETE_SEGMENTS",
    }
}

fn new_track_reads(settings: &TrackingSettings) -> [(&'static str, ShownValue); 13] {
    [
        ("MovieTrackingSettings.default_pattern_size", whole(settings.default_pattern_size)),
        ("MovieTrackingSettings.default_search_size", whole(settings.default_search_size)),
        ("MovieTrackingSettings.default_motion_model", choice(settings.default_motion_model.identifier())),
        ("MovieTrackingSettings.default_pattern_match", choice(settings.default_pattern_match.identifier())),
        ("MovieTrackingSettings.use_default_brute", flag(settings.use_default_brute)),
        ("MovieTrackingSettings.use_default_normalization", flag(settings.use_default_normalization)),
        ("MovieTrackingSettings.use_default_red_channel", flag(settings.use_default_red_channel)),
        ("MovieTrackingSettings.use_default_green_channel", flag(settings.use_default_green_channel)),
        ("MovieTrackingSettings.use_default_blue_channel", flag(settings.use_default_blue_channel)),
        ("MovieTrackingSettings.default_weight", real(settings.default_weight)),
        ("MovieTrackingSettings.default_correlation_min", real(settings.default_correlation_min)),
        ("MovieTrackingSettings.default_margin", whole(settings.default_margin)),
        ("MovieTrackingSettings.use_default_mask", flag(settings.use_default_mask)),
    ]
}

fn solve_reads(settings: &TrackingSettings) -> [(&'static str, ShownValue); 11] {
    let refined = settings.refine_intrinsics;

    [
        ("MovieTrackingSettings.use_tripod_solver", flag(settings.use_tripod_solver)),
        ("MovieTrackingSettings.use_keyframe_selection", flag(settings.use_keyframe_selection)),
        ("MovieTrackingSettings.refine_intrinsics_focal_length", flag(refined.focal_length)),
        ("MovieTrackingSettings.refine_intrinsics_principal_point", flag(refined.principal_point)),
        ("MovieTrackingSettings.refine_intrinsics_radial_distortion", flag(refined.radial_distortion)),
        ("MovieTrackingSettings.refine_intrinsics_tangential_distortion", flag(refined.tangential_distortion)),
        ("MovieTrackingSettings.clean_frames", whole(settings.clean_frames)),
        ("MovieTrackingSettings.clean_error", real(settings.clean_error)),
        ("MovieTrackingSettings.clean_action", choice(clean_action_identifier(settings.clean_action))),
        ("MovieTrackingSettings.distance", real(settings.distance)),
        ("MovieTrackingSettings.object_distance", real(settings.object_distance)),
    ]
}

fn object_reads(object: &TrackingObject) -> [(&'static str, ShownValue); 4] {
    [
        ("MovieTrackingObject.is_camera", flag(object.is_camera)),
        ("MovieTrackingObject.scale", real(object.scale)),
        ("MovieTrackingObject.keyframe_a", whole(object.keyframe_a)),
        ("MovieTrackingObject.keyframe_b", whole(object.keyframe_b)),
    ]
}

pub fn clip_tracking_reads(tracking: &MovieTracking) -> Vec<(&'static str, ShownValue)> {
    let distortion_model = choice(tracking.camera.distortion_model.identifier());
    let mut reads = vec![("MovieTrackingCamera.distortion_model", distortion_model)];

    reads.extend(new_track_reads(&tracking.settings));
    reads.extend(solve_reads(&tracking.settings));

    if let Some(object) = tracking.objects.get(tracking.active_object_index) {
        reads.extend(object_reads(object));
    }

    reads
}

pub fn insert_clip_tracking_reads(live: &mut HashMap<String, LiveProperty>, engine: &EngineSnapshot) {
    let Some(clip) = engine.editors_movie_clip() else { return };

    for (path, shown) in clip_tracking_reads(&clip.tracking) {
        let reading = LiveProperty { value: shown, control: None, settable: false, arrives: None };

        live.insert(path.to_owned(), reading);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown_at(tracking: &MovieTracking, path: &str) -> Option<ShownValue> {
        clip_tracking_reads(tracking).into_iter().find(|(read, _)| *read == path).map(|(_, shown)| shown)
    }

    #[test]
    fn the_tracking_panels_read_the_clips_own_settings() {
        let mut tracking = MovieTracking::default();

        tracking.settings.default_pattern_size = 33;
        tracking.settings.clean_action = CleanAction::DeleteTrack;
        tracking.settings.refine_intrinsics.focal_length = true;

        assert_eq!(shown_at(&tracking, "MovieTrackingSettings.default_pattern_size"), Some(ShownValue::Whole(33)));
        assert_eq!(
            shown_at(&tracking, "MovieTrackingSettings.clean_action"),
            Some(ShownValue::Choice("DELETE_TRACK".to_owned()))
        );
        assert_eq!(
            shown_at(&tracking, "MovieTrackingSettings.refine_intrinsics_focal_length"),
            Some(ShownValue::Flag(true))
        );
    }

    #[test]
    fn the_object_panel_reads_the_active_tracking_object() {
        let mut tracking = MovieTracking::default();

        tracking.objects.push(TrackingObject { is_camera: false, scale: 2.0, ..TrackingObject::default() });

        assert_eq!(shown_at(&tracking, "MovieTrackingObject.is_camera"), Some(ShownValue::Flag(true)));

        tracking.active_object_index = 1;

        assert_eq!(shown_at(&tracking, "MovieTrackingObject.is_camera"), Some(ShownValue::Flag(false)));
        assert_eq!(shown_at(&tracking, "MovieTrackingObject.scale"), Some(ShownValue::Real(2.0)));
    }
}
