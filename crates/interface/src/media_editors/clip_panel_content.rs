use melyth_action_values::video_editing::tracking::movie_clip::MovieClip;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::properties_content::{ListContent, PropertiesContent};
use crate::region::mask_panel_rows::{MASK_LAYERS_LIST, active_mask_layer_path};
use crate::region::path_key_quoting::quoted;
use crate::region::property_press::property_action_of;

const OBJECTS_LIST: &str = "objects";
const LOCATION_TRACKS_LIST: &str = "tracks";
const ROTATION_TRACKS_LIST: &str = "rotation_tracks";
const PLANE_TRACK_ROOT: &str = "tracking.plane_tracks.active";
const CLIP_OWNER_ROOTS: [(&str, &str); 11] = [
    ("MovieClip", ""),
    ("ColorManagedInputColorspaceSettings", "colorspace_settings"),
    ("MovieClipProxy", "proxy"),
    ("MovieClipUser", "user"),
    ("MovieTrackingSettings", "tracking.settings"),
    ("MovieTrackingCamera", "tracking.camera"),
    ("MovieTrackingStabilization", "tracking.stabilization"),
    ("MovieTrackingDopesheet", "tracking.dopesheet"),
    ("MovieTrackingObject", "tracking.objects.active"),
    ("MovieTrackingTrack", "tracking.tracks.active"),
    ("MovieTrackingPlaneTrack", PLANE_TRACK_ROOT),
];

pub fn clip_path(clip: &MovieClip, holder: &str) -> String {
    let name = quoted(&clip.name);
    let separator = if holder.is_empty() { "" } else { "." };

    format!("movieclips[\"{name}\"]{separator}{holder}")
}

fn listed(rows: Vec<String>, active: usize) -> ListContent {
    ListContent {
        active: (active < rows.len()).then_some(active),
        rows,
        arrival: None,
        checks: Vec::new(),
        icons: Vec::new(),
    }
}

fn stabilizing_tracks(clip: &MovieClip, for_rotation: bool) -> Vec<String> {
    let Some(camera) = clip.tracking.camera_object() else { return Vec::new() };

    camera
        .tracks
        .iter()
        .filter(|track| if for_rotation { track.use_2d_stabilization_rotation } else { track.use_2d_stabilization })
        .map(|track| track.name.clone())
        .collect()
}

pub fn add_clip_panel_content(clip: &MovieClip, content: &mut PropertiesContent) {
    let tracking = &clip.tracking;
    let stabilization = &tracking.stabilization;
    let objects = tracking.objects.iter().map(|object| object.name.clone()).collect();

    content.owner_roots.extend(CLIP_OWNER_ROOTS.map(|(owner, holder)| (owner.to_owned(), clip_path(clip, holder))));
    content.add_list((OBJECTS_LIST.to_owned(), listed(objects, tracking.active_object_index)));
    content.add_list((
        LOCATION_TRACKS_LIST.to_owned(),
        listed(stabilizing_tracks(clip, false), stabilization.active_track_index),
    ));
    content.add_list((
        ROTATION_TRACKS_LIST.to_owned(),
        listed(stabilizing_tracks(clip, true), stabilization.active_rotation_track_index),
    ));
}

pub fn clip_panel_reads(clip: &MovieClip) -> [(String, ShownValue); 3] {
    let object = clip.tracking.active_object();
    let track = object.and_then(|held| held.active_track());
    let plane_track = object.and_then(|held| held.plane_tracks.get(held.active_plane_track?));

    [
        ("MovieTrackingTracks.active".to_owned(), ShownValue::Flag(track.is_some())),
        ("MovieTrackingPlaneTracks.active".to_owned(), ShownValue::Flag(plane_track.is_some())),
        (
            format!("{}.image", clip_path(clip, PLANE_TRACK_ROOT)),
            ShownValue::Flag(plane_track.is_some_and(|found| found.image.is_some())),
        ),
    ]
}

fn active_row_path(clip: &MovieClip, list: &str) -> Option<String> {
    let setting = match list {
        OBJECTS_LIST => "tracking.active_object_index",
        LOCATION_TRACKS_LIST => "tracking.stabilization.active_track_index",
        ROTATION_TRACKS_LIST => "tracking.stabilization.active_rotation_track_index",
        _ => return None,
    };

    Some(clip_path(clip, setting))
}

pub fn clip_list_action(engine: &dyn SnapshotReads, operation: &PressedOperation) -> Option<Action> {
    let PressedOperation::ListRow(row) = operation else { return None };
    let path = if row.list == MASK_LAYERS_LIST {
        active_mask_layer_path(&engine.edited_mask()?.name)
    } else {
        active_row_path(engine.editors_movie_clip()?, &row.list)?
    };
    let index = i64::try_from(row.index).ok()?;

    property_action_of(engine, &path, &ShownValue::Whole(index), None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::tracking::tracker::track::TrackingTrack;
    use melyth_action_values::video_editing::tracking_tracker_movie_clip_object::TrackingObject;

    fn tracked_clip() -> MovieClip {
        let track = |name: &str, stabilizes: bool| TrackingTrack {
            name: name.to_owned(),
            use_2d_stabilization: stabilizes,
            ..TrackingTrack::default()
        };
        let mut clip = MovieClip { name: "Plate \"A\"".to_owned(), ..MovieClip::default() };

        clip.tracking.objects = vec![TrackingObject {
            tracks: vec![track("Left", false), track("Right", true)],
            active_track: Some(1),
            ..TrackingObject::default()
        }];

        clip
    }

    #[test]
    fn the_panels_edit_the_shown_clips_own_settings() {
        let mut content = PropertiesContent::default();

        add_clip_panel_content(&tracked_clip(), &mut content);

        assert_eq!(content.root_of("sidebar", "MovieClip"), Some(r#"movieclips["Plate \"A\""]"#));
        assert_eq!(
            content.root_of("sidebar", "MovieTrackingTrack"),
            Some(r#"movieclips["Plate \"A\""].tracking.tracks.active"#)
        );
    }

    #[test]
    fn the_stabilization_list_holds_only_its_own_tracks() {
        let mut content = PropertiesContent::default();

        add_clip_panel_content(&tracked_clip(), &mut content);

        assert_eq!(content.lists[LOCATION_TRACKS_LIST].rows, ["Right"]);
        assert!(content.lists[ROTATION_TRACKS_LIST].rows.is_empty());
    }

    #[test]
    fn the_track_panels_know_whether_a_track_is_active() {
        let mut clip = tracked_clip();

        assert_eq!(clip_panel_reads(&clip)[0].1, ShownValue::Flag(true));

        clip.tracking.objects[0].active_track = None;

        assert_eq!(clip_panel_reads(&clip)[0].1, ShownValue::Flag(false));
    }
}
