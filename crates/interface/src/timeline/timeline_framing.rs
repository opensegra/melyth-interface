use crate::animation_editors::animation_snapshot::FrameRange;
use crate::animation_editors::view_framing::{ViewFraming, with_key_margin};
use crate::timeline::timeline_region::TimelineRegion;
use crate::timeline::timeline_snapshot::TimelineSnapshot;

const SMALLEST_KEY_SPAN_FRAMES: f32 = 1.0;

fn key_frames(snapshot: &TimelineSnapshot, only_selected: bool) -> Option<FrameRange> {
    snapshot.key_frames.iter().filter(|key| !only_selected || key.selected).fold(None, |found, key| {
        Some(match found {
            None => FrameRange { first: key.frame, last: key.frame },
            Some(range) => FrameRange { first: range.first.min(key.frame), last: range.last.max(key.frame) },
        })
    })
}

fn scene_frames(snapshot: &TimelineSnapshot) -> FrameRange {
    let first = snapshot.frame_start as f32;

    FrameRange { first, last: (snapshot.frame_end as f32).max(first + SMALLEST_KEY_SPAN_FRAMES) }
}

fn centred(frame: f32, span: f32) -> FrameRange {
    FrameRange { first: frame - 0.5 * span, last: frame + 0.5 * span }
}

pub fn framed_frames(
    snapshot: &TimelineSnapshot,
    framing: ViewFraming,
    shown: FrameRange,
    width_points: f32,
) -> Option<FrameRange> {
    let keys = match framing {
        ViewFraming::All => key_frames(snapshot, false).unwrap_or_else(|| scene_frames(snapshot)),
        ViewFraming::Selected => key_frames(snapshot, true)?,
        ViewFraming::SceneRange => scene_frames(snapshot),
        ViewFraming::CurrentFrame => return Some(centred(snapshot.current_frame, shown.span())),
        ViewFraming::SelectedChannels => return None,
    };

    if keys.span() < SMALLEST_KEY_SPAN_FRAMES {
        return Some(centred(0.5 * (keys.first + keys.last), shown.span()));
    }

    Some(with_key_margin(keys, width_points))
}

impl TimelineRegion {
    pub fn frame_timeline(&mut self, framing: ViewFraming) -> bool {
        let shown = self.view_range();
        let width_points = shown.span() * self.points_per_frame();
        let Some(frames) = framed_frames(self.snapshot(), framing, shown, width_points) else { return false };

        self.adopt_shared_frames(frames);

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeline::timeline_snapshot::MarkedKey;

    const SHOWN: FrameRange = FrameRange { first: 0.0, last: 100.0 };

    fn keyed(frames: &[(f32, bool)]) -> TimelineSnapshot {
        TimelineSnapshot {
            frame_start: 1,
            frame_end: 250,
            current_frame: 60.0,
            key_frames: frames
                .iter()
                .map(|(frame, selected)| MarkedKey { frame: *frame, selected: *selected })
                .collect(),
            ..TimelineSnapshot::default()
        }
    }

    #[test]
    fn frame_all_shows_the_keys_and_the_scene_when_there_are_none() {
        let keys = framed_frames(&keyed(&[(10.0, false), (50.0, false)]), ViewFraming::All, SHOWN, 800.0);
        let scene = framed_frames(&keyed(&[]), ViewFraming::All, SHOWN, 800.0);

        assert_eq!(keys, Some(FrameRange { first: 8.0, last: 52.0 }));
        assert!(scene.is_some_and(|frames| frames.first < 1.0 && frames.last > 250.0));
    }

    #[test]
    fn going_to_the_current_frame_keeps_the_zoom() {
        let framed = framed_frames(&keyed(&[]), ViewFraming::CurrentFrame, SHOWN, 800.0);

        assert_eq!(framed, Some(FrameRange { first: 10.0, last: 110.0 }));
    }

    #[test]
    fn frame_selected_leaves_the_view_alone_without_selected_keys() {
        assert_eq!(framed_frames(&keyed(&[(10.0, false)]), ViewFraming::Selected, SHOWN, 800.0), None);
    }
}
