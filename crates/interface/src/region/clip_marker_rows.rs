use glam::Vec2;
use melyth_action_values::tracking::tracker::marker::TrackingMarker;
use melyth_action_values::tracking::tracker::track::TrackingTrack;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClip;
use melyth_actions::actions_clip::clip_action::ClipAction;
use melyth_actions::actions_clip::clip_action_choices::MarkerArea;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::region::live_property::LiveProperty;
use crate::region::text_editor_rows::settable_row;

const MARKER_PREFIX: &str = "MovieTrackingMarker.";
const ENABLED_FIELD: &str = "enabled";
const FARTHEST_FRAMES: f32 = 10.0;
const SMALLEST_SIZE_PIXELS: f64 = 3.0;
const PIXEL_PRECISION: u8 = 2;

pub fn current_clip_frame(engine: &dyn SnapshotReads, clip: &MovieClip) -> i32 {
    let scene_frame = engine.scene_timing().map_or(1.0, |timing| timing.frame()).round() as i32;

    clip.clip_frame_from_scene_frame(scene_frame)
}

pub fn active_marker_of(clip: &MovieClip, clip_frame: i32) -> Option<(&TrackingTrack, &TrackingMarker)> {
    let track = clip.tracking.active_object()?.active_track()?;

    Some((track, track.marker(clip_frame)?))
}

fn area_of(field: &str) -> Option<MarkerArea> {
    Some(match field {
        "position" => MarkerArea::Position,
        "offset" => MarkerArea::OffsetInPlace,
        "pattern_size" => MarkerArea::PatternSize,
        "search_position" => MarkerArea::SearchWhole,
        "search_size" => MarkerArea::SearchSize,
        _ => return None,
    })
}

fn shown_place(track: &TrackingTrack, marker: &TrackingMarker, area: MarkerArea) -> Option<Vec2> {
    Some(match area {
        MarkerArea::Position => marker.position,
        MarkerArea::OffsetInPlace => track.offset,
        MarkerArea::PatternSize => {
            let (lowest, highest) = marker.pattern_bounds();

            highest - lowest
        }
        MarkerArea::SearchWhole => (marker.search_min + marker.search_max) * 0.5,
        MarkerArea::SearchSize => marker.search_max - marker.search_min,
        _ => return None,
    })
}

fn pixel_control(area: MarkerArea, frame_size: Vec2) -> PropertyControl {
    let farthest = f64::from(frame_size.max_element() * FARTHEST_FRAMES);
    let minimum =
        if matches!(area, MarkerArea::PatternSize | MarkerArea::SearchSize) { SMALLEST_SIZE_PIXELS } else { -farthest };

    PropertyControl::Vector { length: 2, minimum, maximum: farthest, precision: PIXEL_PRECISION, unit: None }
}

fn marker_row(clip: &MovieClip, clip_frame: i32, field: &str) -> Option<LiveProperty> {
    let (track, marker) = active_marker_of(clip, clip_frame)?;

    if field == ENABLED_FIELD {
        return Some(settable_row(ShownValue::Flag(!marker.disabled), PropertyControl::Toggle));
    }

    let area = area_of(field)?;
    let frame_size = clip.frame_size();
    let pixels = shown_place(track, marker, area)? * frame_size;
    let shown = ShownValue::Reals(vec![f64::from(pixels.x), f64::from(pixels.y)]);

    Some(settable_row(shown, pixel_control(area, frame_size)))
}

fn slide_of(area: MarkerArea, offset: Option<[f32; 2]>) -> Action {
    Action::Clip(ClipAction::SlideMarker {
        offset,
        area: Some(area),
        corner: None,
        track: None,
        clip: None,
        frame: None,
        gesture: None,
    })
}

fn marker_edit(clip: &MovieClip, clip_frame: i32, field: &str, shown: &ShownValue) -> Option<Action> {
    let (track, marker) = active_marker_of(clip, clip_frame)?;

    match shown {
        ShownValue::Flag(enabled) if field == ENABLED_FIELD => {
            Some(slide_of(if *enabled { MarkerArea::Enabled } else { MarkerArea::Disabled }, None))
        }
        ShownValue::Reals(reals) => {
            let [across, up] = reals.as_slice() else { return None };
            let area = area_of(field)?;
            let wanted = Vec2::new(*across as f32, *up as f32) / clip.frame_size();

            Some(slide_of(area, Some((wanted - shown_place(track, marker, area)?).to_array())))
        }
        _ => None,
    }
}

pub fn clip_marker_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    let field = path.strip_prefix(MARKER_PREFIX)?;
    let clip = engine.editors_movie_clip()?;

    marker_row(clip, current_clip_frame(engine, clip), field)
}

pub fn clip_marker_request(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    let field = path.strip_prefix(MARKER_PREFIX)?;
    let clip = engine.editors_movie_clip()?;

    marker_edit(clip, current_clip_frame(engine, clip), field, shown)
}

#[cfg(test)]
mod tests {
    use melyth_action_values::video_editing::tracking_tracker_movie_clip_object::TrackingObject;

    use super::*;

    fn tracked_clip() -> MovieClip {
        let marker = TrackingMarker::with_sizes(1, Vec2::new(0.5, 0.25), Vec2::splat(0.05), Vec2::splat(0.1));
        let track = TrackingTrack { markers: vec![marker], ..TrackingTrack::default() };
        let mut clip = MovieClip { size: [200, 100], ..MovieClip::default() };

        clip.tracking.objects =
            vec![TrackingObject { tracks: vec![track], active_track: Some(0), ..TrackingObject::default() }];

        clip
    }

    fn slide(action: Option<Action>) -> (MarkerArea, Vec2) {
        let Some(Action::Clip(ClipAction::SlideMarker { offset, area: Some(area), .. })) = action else {
            panic!("the row slides the marker")
        };

        (area, Vec2::from_array(offset.unwrap_or_default()))
    }

    #[test]
    fn the_marker_rows_show_pixels() {
        let shown = |field: &str| marker_row(&tracked_clip(), 1, field).map(|row| row.value);
        let Some(ShownValue::Reals(size)) = shown("search_size") else { panic!("the size has two numbers") };

        assert_eq!(shown("enabled"), Some(ShownValue::Flag(true)));
        assert_eq!(shown("position"), Some(ShownValue::Reals(vec![100.0, 25.0])));
        assert!((size[0] - 40.0).abs() < 0.001 && (size[1] - 20.0).abs() < 0.001);
        assert!(shown("frame").is_none());
    }

    #[test]
    fn a_typed_number_becomes_the_movement_from_the_shown_one() {
        let clip = tracked_clip();
        let (area, offset) = slide(marker_edit(&clip, 1, "position", &ShownValue::Reals(vec![120.0, 25.0])));

        assert_eq!(area, MarkerArea::Position);
        assert!((offset - Vec2::new(0.1, 0.0)).length() < 1e-6);
        assert_eq!(slide(marker_edit(&clip, 1, "enabled", &ShownValue::Flag(false))).0, MarkerArea::Disabled);
    }
}
