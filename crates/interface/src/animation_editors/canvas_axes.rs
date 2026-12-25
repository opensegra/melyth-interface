use melyth_interface_draw::point_rect::PointRect;

use crate::animation_editors::animation_snapshot::FrameRange;

const OPENING_MARGIN_FRAMES: f32 = 10.0;
const SMALLEST_SPAN_FRAMES: f32 = 2.0;
const LARGEST_SPAN_FRAMES: f32 = 2_000_000.0;
const SMALLEST_SPAN_VALUES: f32 = 0.001;
const LARGEST_SPAN_VALUES: f32 = 1.0e9;
const ZOOM_PER_SCROLL_POINT: f32 = 0.01;
const FITTED_VALUE_MARGIN: f32 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValueRange {
    pub bottom: f32,
    pub top: f32,
}

impl ValueRange {
    pub const OPENING: ValueRange = ValueRange { bottom: -1.2, top: 1.2 };

    pub fn span(&self) -> f32 {
        self.top - self.bottom
    }

    pub fn fitted(lowest: f32, highest: f32) -> Self {
        let span = (highest - lowest).max(SMALLEST_SPAN_VALUES * 100.0);
        let middle = 0.5 * (lowest + highest);
        let half = 0.5 * span * (1.0 + 2.0 * FITTED_VALUE_MARGIN);

        Self { bottom: middle - half, top: middle + half }
    }
}

pub fn opening_frames(frame_start: i32, frame_end: i32) -> FrameRange {
    let first = frame_start as f32 - OPENING_MARGIN_FRAMES;
    let last = (frame_end as f32 + OPENING_MARGIN_FRAMES).max(first + SMALLEST_SPAN_FRAMES);

    FrameRange { first, last }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasAxes {
    pub frames: FrameRange,
    pub values: ValueRange,
    pub plot: PointRect,
}

impl CanvasAxes {
    pub fn points_per_frame(&self) -> f32 {
        let span = self.frames.span();
        if span <= 0.0 || self.plot.width <= 0.0 {
            return 1.0;
        }

        self.plot.width / span
    }

    pub fn points_per_value(&self) -> f32 {
        let span = self.values.span();
        if span <= 0.0 || self.plot.height <= 0.0 {
            return 1.0;
        }

        self.plot.height / span
    }

    pub fn x_of_frame(&self, frame: f32) -> f32 {
        self.plot.x + (frame - self.frames.first) * self.points_per_frame()
    }

    pub fn frame_at_x(&self, x: f32) -> f32 {
        self.frames.first + (x - self.plot.x) / self.points_per_frame()
    }

    pub fn y_of_value(&self, shown_value: f32) -> f32 {
        self.plot.max_y() - (shown_value - self.values.bottom) * self.points_per_value()
    }

    pub fn value_at_y(&self, y: f32) -> f32 {
        self.values.bottom + (self.plot.max_y() - y) / self.points_per_value()
    }

    pub fn pan_by_points(&mut self, delta_x_points: f32, delta_y_points: f32) {
        let delta_frames = delta_x_points / self.points_per_frame();
        let delta_values = delta_y_points / self.points_per_value();

        self.frames.first -= delta_frames;
        self.frames.last -= delta_frames;
        self.values.bottom += delta_values;
        self.values.top += delta_values;
    }

    pub fn zoom_frames(&mut self, scroll_points: f32, around_x: f32) {
        self.scale_frames((-scroll_points * ZOOM_PER_SCROLL_POINT).exp(), around_x);
    }

    pub fn scale_frames(&mut self, factor: f32, around_x: f32) {
        let anchor = self.frame_at_x(around_x);
        let span = (self.frames.span() * factor).clamp(SMALLEST_SPAN_FRAMES, LARGEST_SPAN_FRAMES);
        let anchor_fraction = if self.plot.width > 0.0 { (around_x - self.plot.x) / self.plot.width } else { 0.5 };
        let first = anchor - span * anchor_fraction;

        self.frames = FrameRange { first, last: first + span };
    }

    pub fn zoom_values(&mut self, scroll_points: f32, around_y: f32) {
        let factor = (-scroll_points * ZOOM_PER_SCROLL_POINT).exp();
        let anchor = self.value_at_y(around_y);
        let span = (self.values.span() * factor).clamp(SMALLEST_SPAN_VALUES, LARGEST_SPAN_VALUES);
        let anchor_fraction =
            if self.plot.height > 0.0 { (self.plot.max_y() - around_y) / self.plot.height } else { 0.5 };
        let bottom = anchor - span * anchor_fraction;

        self.values = ValueRange { bottom, top: bottom + span };
    }
}
