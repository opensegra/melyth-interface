use super::*;
use crate::animation_editors::animation_snapshot::FrameRange as ShownFrames;
use crate::media_editors::time_strip::{TimeStrip, paint_playhead, paint_ruler};
use crate::region::frame_clock::FrameClock;
use melyth_foundation::interface_theme::space_colours::SpaceKind;

const SCRUB_GESTURE_BASE: u64 = 1 << 49;
const LARGEST_FRAME: f32 = 1_048_574.0;

fn whole_range_view(strip: PointRect, timing: &FrameTiming) -> FrameView {
    let first = timing.frame_start as f32;
    let last = timing.frame_end.max(timing.frame_start.saturating_add(1)) as f32;

    FrameView { range: ShownFrames { first, last }, width_points: strip.width }
}

pub(super) fn lay_out_scrubbing_region(painter: &mut MediaPainter<'_>, strip: PointRect, timing: &FrameTiming) {
    if strip.width <= 0.0 || strip.height <= 0.0 {
        return;
    }

    let shown = TimeStrip {
        strip,
        body: strip,
        frames: whole_range_view(strip, timing),
        clock: FrameClock { frames_per_second: timing.frames_per_second, ..timing.clock },
        current_frame: timing.current_frame,
        space: SpaceKind::Sequencer,
    };
    let major = shown.major_step(painter);

    painter.push_clip(strip);
    paint_ruler(painter, &shown, major);
    paint_playhead(painter, &shown);
    painter.pop_clip();
}

impl MediaEditorRegion {
    pub(super) fn begin_scrub(
        &mut self,
        point: RegionPoint,
        across_range: bool,
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) {
        self.scrub_count += 1;

        let gesture = SCRUB_GESTURE_BASE + self.scrub_count;
        let frame = self.scrubbed_frame(point, across_range, geometry);

        self.gesture = Some(PointerGesture::Scrub { gesture, frame, across_range });
        self.scrub_to(frame, gesture, reply);
    }

    pub(super) fn continue_scrub(
        &mut self,
        point: RegionPoint,
        (gesture, frame, across_range): (u64, i64, bool),
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) {
        let under = self.scrubbed_frame(point, across_range, geometry);
        if under == frame {
            return;
        }

        self.gesture = Some(PointerGesture::Scrub { gesture, frame: under, across_range });
        self.scrub_to(under, gesture, reply);
    }

    fn scrubbed_frame(&self, point: RegionPoint, across_range: bool, geometry: &MediaGeometry) -> i64 {
        let whole_range = geometry.scrubbing.filter(|_| across_range).zip(timing_of(&self.snapshot));
        let Some((strip, timing)) = whole_range else { return self.frame_under(point, geometry) };

        whole_range_view(strip, timing).frame_at_x(point.x - strip.x).round() as i64
    }

    fn scrub_to(&mut self, frame: i64, gesture: u64, reply: &mut RegionReply) {
        let MediaContent::Sequencer { timing, .. } = &mut self.snapshot.content else { return };
        if timing.current_frame == frame as f32 {
            return;
        }

        timing.current_frame = frame as f32;
        self.forget_layout();
        reply.redraw = true;
        reply.commands.push(RegionCommand::SetProperty {
            field: FRAME_CURRENT_PATH.to_owned().into(),
            value: ShownValue::Whole(frame),
            gesture: Some(gesture),
        });
    }

    pub(super) fn frame_under(&self, point: RegionPoint, geometry: &MediaGeometry) -> i64 {
        let frame = self.frame_view(geometry).frame_at_x(point.x - geometry.rows.x);

        frame.round().clamp(-LARGEST_FRAME, LARGEST_FRAME) as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scrubbing_region_spans_the_whole_playback_range() {
        let strip = PointRect::new(0.0, 0.0, 100.0, 23.0);
        let timing = FrameTiming { frame_start: 1, frame_end: 101, ..FrameTiming::default() };
        let shown = whole_range_view(strip, &timing);

        assert_eq!(shown.frame_at_x(0.0), 1.0);
        assert_eq!(shown.frame_at_x(100.0), 101.0);
    }

    #[test]
    fn a_range_of_one_frame_still_has_a_width() {
        let strip = PointRect::new(0.0, 0.0, 100.0, 23.0);
        let timing = FrameTiming { frame_start: 5, frame_end: 5, ..FrameTiming::default() };

        assert_eq!(whole_range_view(strip, &timing).range.span(), 1.0);
    }
}
