use crate::animation_editors::animation_snapshot::FrameRange;

const OPENING_MARGIN_FRAMES: f32 = 10.0;
const SMALLEST_SPAN_FRAMES: f32 = 2.0;
const LARGEST_SPAN_FRAMES: f32 = 2_000_000.0;
const ZOOM_PER_SCROLL_POINT: f32 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameView {
    pub range: FrameRange,
    pub width_points: f32,
}

impl FrameView {
    pub fn opening(frame_start: i32, frame_end: i32, width_points: f32) -> Self {
        let first = frame_start as f32 - OPENING_MARGIN_FRAMES;
        let last = (frame_end as f32 + OPENING_MARGIN_FRAMES).max(first + SMALLEST_SPAN_FRAMES);

        Self { range: FrameRange { first, last }, width_points }
    }

    pub fn points_per_frame(&self) -> f32 {
        let span = self.range.span();
        if span <= 0.0 {
            return 1.0;
        }

        self.width_points / span
    }

    pub fn x_of_frame(&self, frame: f32) -> f32 {
        (frame - self.range.first) * self.points_per_frame()
    }

    pub fn frame_at_x(&self, x: f32) -> f32 {
        self.range.first + x / self.points_per_frame()
    }

    pub fn pan_by_points(&mut self, delta_points: f32) {
        let delta_frames = delta_points / self.points_per_frame();

        self.range.first -= delta_frames;
        self.range.last -= delta_frames;
    }

    pub fn zoom_by_scroll(&mut self, scroll_points: f32, around_x: f32) {
        let factor = (-scroll_points * ZOOM_PER_SCROLL_POINT).exp();
        let anchor = self.frame_at_x(around_x);
        let span = (self.range.span() * factor).clamp(SMALLEST_SPAN_FRAMES, LARGEST_SPAN_FRAMES);
        let anchor_fraction = if self.width_points > 0.0 { around_x / self.width_points } else { 0.5 };
        let first = anchor - span * anchor_fraction;

        self.range = FrameRange { first, last: first + span };
    }
}

pub fn visible_multiples(view: &FrameView, step: i64) -> std::ops::RangeInclusive<i64> {
    let step_frames = step.max(1) as f32;
    let first = (view.range.first / step_frames).ceil() as i64;
    let last = (view.range.last / step_frames).floor() as i64;

    first..=last
}
