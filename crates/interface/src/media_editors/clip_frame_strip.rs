use melyth_action_values::video_editing::tracking::movie_clip::MovieClip;
use melyth_action_values::video_editing::tracking_tracker_movie_clip_object::TrackingObject;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const REACH_POINTS: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipFrameKind {
    Held,
    Keyed,
    Tracked,
    Unsolved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipFrameSpan {
    pub first: i32,
    pub last: i32,
    pub kind: ClipFrameKind,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipFrameStrip {
    pub scene_frames: [i32; 2],
    pub current_frame: i32,
    pub spans: Vec<ClipFrameSpan>,
    pub solver_keyframes: Option<[i32; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MarkedFrame {
    frame: i32,
    disabled: bool,
    tracked: bool,
}

fn marked_frames(object: &TrackingObject) -> Vec<MarkedFrame> {
    if let Some(track) = object.active_track.and_then(|index| object.tracks.get(index)) {
        return track
            .markers
            .iter()
            .map(|marker| MarkedFrame { frame: marker.frame, disabled: marker.disabled, tracked: marker.tracked })
            .collect();
    }

    let active_plane = object.active_plane_track.and_then(|index| object.plane_tracks.get(index));

    active_plane
        .into_iter()
        .flat_map(|plane_track| &plane_track.markers)
        .map(|marker| MarkedFrame { frame: marker.frame, disabled: marker.disabled, tracked: marker.tracked })
        .collect()
}

fn track_spans(marked: &[MarkedFrame], [first_frame, last_frame]: [i32; 2]) -> Vec<ClipFrameSpan> {
    let mut spans = Vec::new();

    if let Some(first) = marked.first().filter(|first| !first.disabled) {
        spans.push(ClipFrameSpan { first: first_frame, last: first.frame - 1, kind: ClipFrameKind::Held });
    }

    for (index, marker) in marked.iter().enumerate().filter(|(_, marker)| !marker.disabled) {
        let kind = if marker.tracked { ClipFrameKind::Tracked } else { ClipFrameKind::Keyed };
        let held_until = marked.get(index + 1).map_or(last_frame, |next| next.frame - 1);

        spans.push(ClipFrameSpan { first: marker.frame, last: marker.frame, kind });
        spans.push(ClipFrameSpan { first: marker.frame + 1, last: held_until, kind: ClipFrameKind::Held });
    }

    spans
}

fn unsolved_spans(object: &TrackingObject, [first_frame, last_frame]: [i32; 2]) -> Vec<ClipFrameSpan> {
    if !object.reconstruction.is_valid {
        return Vec::new();
    }

    let mut spans = Vec::new();
    let mut unsolved_from = first_frame;

    for camera in object.reconstruction.cameras.iter().filter(|camera| camera.frame >= first_frame) {
        spans.push(ClipFrameSpan { first: unsolved_from, last: camera.frame - 1, kind: ClipFrameKind::Unsolved });
        unsolved_from = camera.frame + 1;
    }

    spans.push(ClipFrameSpan { first: unsolved_from, last: last_frame, kind: ClipFrameKind::Unsolved });

    spans
}

impl ClipFrameStrip {
    pub fn of_clip(clip: &MovieClip, scene_frames: [i32; 2], current_frame: i32) -> Self {
        let Some(object) = clip.tracking.active_object() else {
            return Self { scene_frames, current_frame, ..Self::default() };
        };

        let clip_frames = scene_frames.map(|frame| clip.clip_frame_from_scene_frame(frame));
        let spans = track_spans(&marked_frames(object), clip_frames)
            .into_iter()
            .chain(unsolved_spans(object, clip_frames))
            .map(|span| ClipFrameSpan {
                first: clip.scene_frame_from_clip_frame(span.first.max(clip_frames[0])),
                last: clip.scene_frame_from_clip_frame(span.last.min(clip_frames[1])),
                kind: span.kind,
            })
            .filter(|span| span.first <= span.last)
            .collect();
        let keyframes = [object.keyframe_a, object.keyframe_b];

        Self {
            scene_frames,
            current_frame,
            spans,
            solver_keyframes: Some(keyframes.map(|frame| clip.scene_frame_from_clip_frame(frame))),
        }
    }

    pub fn points_per_frame(&self, area: PointRect) -> f32 {
        area.width / (self.scene_frames[1] - self.scene_frames[0] + 1).max(1) as f32
    }

    pub fn x_of(&self, area: PointRect, frame: i32) -> f32 {
        area.x + (frame - self.scene_frames[0]) as f32 * self.points_per_frame(area)
    }

    pub fn is_reached(area: PointRect, point: RegionPoint) -> bool {
        area.contains(point) && point.y >= area.max_y() - REACH_POINTS * reference_scale_roots().ui_scale_factor
    }

    pub fn frame_at(&self, area: PointRect, point: RegionPoint) -> i32 {
        let along = (point.x - area.x) / self.points_per_frame(area).max(f32::MIN_POSITIVE);

        self.scene_frames[0] + along.floor() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked(frame: i32, disabled: bool, tracked: bool) -> MarkedFrame {
        MarkedFrame { frame, disabled, tracked }
    }

    #[test]
    fn frames_between_markers_are_held_until_a_disabled_marker() {
        let spans = track_spans(&[marked(3, false, false), marked(5, false, true), marked(6, true, false)], [1, 10]);
        let shown: Vec<_> = spans
            .iter()
            .filter(|span| span.first <= span.last)
            .map(|span| (span.first, span.last, span.kind))
            .collect();

        assert_eq!(
            shown,
            vec![
                (1, 2, ClipFrameKind::Held),
                (3, 3, ClipFrameKind::Keyed),
                (4, 4, ClipFrameKind::Held),
                (5, 5, ClipFrameKind::Tracked),
            ]
        );
    }

    #[test]
    fn the_strip_spreads_the_scene_over_the_width() {
        let strip = ClipFrameStrip { scene_frames: [11, 20], ..ClipFrameStrip::default() };
        let area = PointRect::new(100.0, 0.0, 200.0, 300.0);
        let at = |x: f32, y: f32| RegionPoint { x, y };

        assert_eq!(strip.frame_at(area, at(100.0, 295.0)), 11);
        assert_eq!(strip.frame_at(area, at(299.0, 295.0)), 20);
        assert!(ClipFrameStrip::is_reached(area, at(150.0, 299.0)));
        assert!(!ClipFrameStrip::is_reached(area, at(150.0, 200.0)));
    }
}
