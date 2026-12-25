use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct ScreenFrameView {
    pub first_frame: f64,
    pub points_per_frame: f64,
}

impl ScreenFrameView {
    pub const MINIMUM_POINTS_PER_FRAME: f64 = 0.02;
    pub const MAXIMUM_POINTS_PER_FRAME: f64 = 200.0;

    pub fn fitted(start: i64, end: i64, width: f64) -> Self {
        let span = (end - start).max(1) as f64;
        let margin = span * 0.02;

        Self { first_frame: start as f64 - margin, points_per_frame: width.max(1.0) / (span + 2.0 * margin) }
    }

    pub fn x_of(&self, frame: f64) -> f64 {
        (frame - self.first_frame) * self.points_per_frame
    }

    pub fn frame_at_x(&self, x: f64) -> f64 {
        self.first_frame + x / self.points_per_frame
    }

    pub fn pan_by_points(&mut self, points: f64) {
        self.first_frame -= points / self.points_per_frame;
    }

    pub fn zoom_by(&mut self, factor: f64, around_x: f64) {
        let anchored = self.frame_at_x(around_x);

        self.points_per_frame =
            (self.points_per_frame * factor).clamp(Self::MINIMUM_POINTS_PER_FRAME, Self::MAXIMUM_POINTS_PER_FRAME);
        self.first_frame = anchored - around_x / self.points_per_frame;
    }

    pub fn label_step(&self, frames_per_second: i64, minimum_spacing: f64) -> i64 {
        let fps = frames_per_second.max(1);
        let mut steps: Vec<i64> = vec![1, 2, 5];

        steps.extend(
            [fps / 4, fps / 2, fps, 2 * fps, 5 * fps, 10 * fps, 30 * fps, 60 * fps]
                .into_iter()
                .filter(|step| *step > 5),
        );
        steps.sort();

        steps.into_iter().find(|step| *step as f64 * self.points_per_frame >= minimum_spacing).unwrap_or(600 * fps)
    }
}
