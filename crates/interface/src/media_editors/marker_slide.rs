use melyth_actions::actions_clip::clip_action::ClipAction;
use melyth_actions::actions_clip::clip_action_choices::MarkerArea;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::region_event::KeyModifiers;
use crate::media_editors::clip_canvas_snapshot::ClipCanvas;

const PICK_REACH_POINTS: f32 = 12.0;
const PRECISE_SHARE: f32 = 0.2;

#[derive(Clone, Debug, PartialEq)]
pub enum SlideHandle {
    Marker { track: String, area: MarkerArea, corner: Option<usize> },
    PlaneCorner { plane_track: String, corner: usize },
    AddedMarker { location: [f32; 2] },
}

#[derive(Clone, Debug, PartialEq)]
pub struct MarkerSlide {
    pub gesture: u64,
    handle: SlideHandle,
    last: [f32; 2],
    travelled: [f32; 2],
    height_per_width: f32,
}

fn moved_by(place: [f32; 2], offset: [f32; 2]) -> [f32; 2] {
    [place[0] + offset[0], place[1] + offset[1]]
}

fn nearest_within_reach<Named>(
    handles: impl Iterator<Item = (Named, [f32; 2])>,
    point: RegionPoint,
    (point_of, scale): (&dyn Fn([f32; 2]) -> RegionPoint, f32),
) -> Option<Named> {
    handles
        .map(|(named, place)| {
            let shown = point_of(place);

            (named, (shown.x - point.x).hypot(shown.y - point.y))
        })
        .min_by(|first, second| first.1.total_cmp(&second.1))
        .filter(|(_, distance)| *distance <= PICK_REACH_POINTS * scale)
        .map(|(named, _)| named)
}

impl SlideHandle {
    pub fn of_marker(
        clip: &ClipCanvas,
        point: RegionPoint,
        placing: (&dyn Fn([f32; 2]) -> RegionPoint, f32),
    ) -> Option<Self> {
        let display = &clip.display;
        let slidable = clip.tracks.iter().filter(|track| track.selected && !track.locked);
        let markers = slidable.filter_map(|track| Some((track, track.marker.filter(|marker| !marker.disabled)?)));
        let handles = markers.flat_map(|(track, marker)| {
            let anchor = marker.position;
            let mut found = vec![(MarkerArea::Position, None, marker.offset_position)];

            if display.show_marker_search {
                let (lowest, highest) = (marker.search_min, marker.search_max);

                found.push((MarkerArea::SearchWhole, None, moved_by(anchor, [lowest[0], highest[1]])));
                found.push((MarkerArea::SearchCorner, None, moved_by(anchor, [highest[0], lowest[1]])));
            }

            if display.show_marker_pattern {
                let corners = marker.pattern_corners;
                let tilt = moved_by(corners[1], corners[2]);

                for (index, corner) in corners.into_iter().enumerate() {
                    found.push((MarkerArea::PatternCorner, Some(index), moved_by(anchor, corner)));
                }

                found.push((MarkerArea::PatternTilt, None, moved_by(anchor, tilt)));
            }

            found.into_iter().map(|(area, corner, place)| ((track, area, corner), place)).collect::<Vec<_>>()
        });
        let (track, area, corner) = nearest_within_reach(handles, point, placing)?;

        Some(Self::Marker { track: track.name.clone(), area, corner })
    }

    pub fn of_plane(
        clip: &ClipCanvas,
        point: RegionPoint,
        placing: (&dyn Fn([f32; 2]) -> RegionPoint, f32),
    ) -> Option<Self> {
        let corners = clip.plane_tracks.iter().filter(|plane_track| plane_track.selected).flat_map(|plane_track| {
            plane_track.corners.into_iter().enumerate().map(move |(corner, place)| ((plane_track, corner), place))
        });
        let (plane_track, corner) = nearest_within_reach(corners, point, placing)?;

        Some(Self::PlaneCorner { plane_track: plane_track.name.clone(), corner })
    }
}

impl MarkerSlide {
    pub fn starting(handle: SlideHandle, gesture: u64, start: [f32; 2], clip: &ClipCanvas) -> Self {
        let height_per_width = clip.height_pixels.max(1) as f32 / clip.width_pixels.max(1) as f32;

        Self { gesture, handle, last: start, travelled: [0.0, 0.0], height_per_width }
    }

    pub fn step_to(&mut self, position: [f32; 2], modifiers: KeyModifiers) -> Option<ClipAction> {
        let across = position[0] - self.last[0];
        let keeps_shape = matches!(self.handle, SlideHandle::Marker { area: MarkerArea::SearchCorner, .. })
            && !(modifiers.control || modifiers.command);
        let up = if keeps_shape { -across / self.height_per_width } else { position[1] - self.last[1] };
        let share = if modifiers.shift { PRECISE_SHARE } else { 1.0 };

        self.last = position;

        if across == 0.0 && up == 0.0 {
            return None;
        }

        self.travelled = moved_by(self.travelled, [across * share, up * share]);

        Some(self.action(Some(self.travelled)))
    }

    pub fn first_action(&self) -> Option<ClipAction> {
        matches!(self.handle, SlideHandle::AddedMarker { .. }).then(|| self.action(None))
    }

    fn action(&self, travelled: Option<[f32; 2]>) -> ClipAction {
        let gesture = Some(self.gesture);

        match &self.handle {
            SlideHandle::Marker { track, area, corner } => ClipAction::SlideMarker {
                offset: travelled,
                area: Some(*area),
                corner: *corner,
                track: Some(track.clone()),
                clip: None,
                frame: None,
                gesture,
            },
            SlideHandle::PlaneCorner { plane_track, corner } => ClipAction::SlidePlaneMarker {
                corner: Some(*corner),
                offset: travelled,
                plane_track: Some(plane_track.clone()),
                clip: None,
                frame: None,
                gesture,
            },
            SlideHandle::AddedMarker { location } => ClipAction::AddMarkerSlide {
                location: Some(*location),
                translate: travelled,
                clip: None,
                frame: None,
                gesture,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media_editors::clip_canvas_snapshot::{ClipMarker, ClipMarkerDisplayShown, ClipPlaneTrack, ClipTrack};

    fn clip() -> ClipCanvas {
        let marker = ClipMarker {
            position: [0.5, 0.5],
            offset_position: [0.5, 0.5],
            pattern_corners: [[-0.1, -0.1], [0.1, -0.1], [0.1, 0.1], [-0.1, 0.1]],
            search_min: [-0.3, -0.3],
            search_max: [0.3, 0.3],
            disabled: false,
        };

        ClipCanvas {
            width_pixels: 200,
            height_pixels: 100,
            tracks: vec![ClipTrack {
                name: "Left".to_owned(),
                marker: Some(marker),
                selected: true,
                ..ClipTrack::default()
            }],
            plane_tracks: vec![ClipPlaneTrack {
                name: "Wall".to_owned(),
                corners: [[0.1, 0.1], [0.9, 0.1], [0.9, 0.9], [0.1, 0.9]],
                selected: true,
                active: true,
            }],
            display: ClipMarkerDisplayShown { show_marker_search: true, ..ClipMarkerDisplayShown::default() },
            ..ClipCanvas::default()
        }
    }

    fn point_of(place: [f32; 2]) -> RegionPoint {
        RegionPoint { x: place[0] * 1000.0, y: (1.0 - place[1]) * 1000.0 }
    }

    fn area_at(clip: &ClipCanvas, place: [f32; 2]) -> Option<(MarkerArea, Option<usize>)> {
        match SlideHandle::of_marker(clip, point_of(place), (&point_of, 1.0))? {
            SlideHandle::Marker { area, corner, .. } => Some((area, corner)),
            _ => None,
        }
    }

    #[test]
    fn each_handle_slides_its_own_part_of_the_marker() {
        let shown = clip();

        assert_eq!(area_at(&shown, [0.5, 0.5]), Some((MarkerArea::Position, None)));
        assert_eq!(area_at(&shown, [0.4, 0.6]), Some((MarkerArea::PatternCorner, Some(3))));
        assert_eq!(area_at(&shown, [0.7, 0.5]), Some((MarkerArea::PatternTilt, None)));
        assert_eq!(area_at(&shown, [0.2, 0.8]), Some((MarkerArea::SearchWhole, None)));
        assert_eq!(area_at(&shown, [0.8, 0.2]), Some((MarkerArea::SearchCorner, None)));
        assert_eq!(area_at(&shown, [0.5, 0.6]), None, "an edge does not slide");
    }

    #[test]
    fn a_locked_unselected_or_hidden_part_has_no_handle() {
        let mut locked = clip();
        let mut unselected = clip();
        let mut without_search = clip();

        locked.tracks[0].locked = true;
        unselected.tracks[0].selected = false;
        without_search.display.show_marker_search = false;

        assert_eq!(area_at(&locked, [0.5, 0.5]), None);
        assert_eq!(area_at(&unselected, [0.5, 0.5]), None);
        assert_eq!(area_at(&without_search, [0.8, 0.2]), None);
    }

    #[test]
    fn a_selected_plane_track_slides_by_its_corners() {
        let found = SlideHandle::of_plane(&clip(), point_of([0.9, 0.9]), (&point_of, 1.0));

        assert_eq!(found, Some(SlideHandle::PlaneCorner { plane_track: "Wall".to_owned(), corner: 2 }));
    }

    #[test]
    fn the_search_corner_keeps_its_shape_until_control_frees_it() {
        let handle = SlideHandle::Marker { track: "Left".to_owned(), area: MarkerArea::SearchCorner, corner: None };
        let offset_with = |modifiers: KeyModifiers| {
            let mut slide = MarkerSlide::starting(handle.clone(), 4, [0.8, 0.2], &clip());

            match slide.step_to([0.9, 0.2], modifiers) {
                Some(ClipAction::SlideMarker { offset: Some(offset), gesture: Some(4), .. }) => offset,
                other => panic!("the corner slides: {other:?}"),
            }
        };
        let kept = offset_with(KeyModifiers::default());
        let freed = offset_with(KeyModifiers { control: true, ..KeyModifiers::default() });

        assert!((kept[0] - 0.1).abs() < 1e-6 && (kept[1] + 0.2).abs() < 1e-6, "{kept:?}");
        assert!((freed[0] - 0.1).abs() < 1e-6 && freed[1] == 0.0, "{freed:?}");
    }

    #[test]
    fn shift_slows_only_the_part_of_the_drag_it_is_held_for() {
        let handle = SlideHandle::AddedMarker { location: [0.5, 0.5] };
        let mut slide = MarkerSlide::starting(handle, 4, [0.5, 0.5], &clip());

        assert!(matches!(slide.first_action(), Some(ClipAction::AddMarkerSlide { translate: None, .. })));
        slide.step_to([0.6, 0.5], KeyModifiers::default());

        let slowed = slide.step_to([0.7, 0.5], KeyModifiers { shift: true, ..KeyModifiers::default() });

        assert!(
            matches!(slowed, Some(ClipAction::AddMarkerSlide { translate: Some([across, _]), .. }) if (across - 0.12).abs() < 1e-6),
            "{slowed:?}"
        );
    }
}
