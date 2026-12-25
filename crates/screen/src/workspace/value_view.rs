use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct ValueView {
    pub middle_value: f64,
    pub points_per_value: f64,
}

impl ValueView {
    pub const MINIMUM_POINTS_PER_VALUE: f64 = 0.0001;
    pub const MAXIMUM_POINTS_PER_VALUE: f64 = 100_000.0;

    pub fn fitted(low: f64, high: f64, height: f64) -> Self {
        let span = (high - low).max(0.0001);

        Self { middle_value: (low + high) / 2.0, points_per_value: height.max(1.0) / (span * 1.2) }
    }

    pub fn y_of(&self, shown_value: f64, height: f64) -> f64 {
        height / 2.0 - (shown_value - self.middle_value) * self.points_per_value
    }

    pub fn value_at_y(&self, y: f64, height: f64) -> f64 {
        self.middle_value + (height / 2.0 - y) / self.points_per_value
    }

    pub fn pan_by_points(&mut self, points: f64) {
        self.middle_value += points / self.points_per_value;
    }

    pub fn zoom_by(&mut self, factor: f64, around_y: f64, height: f64) {
        let anchored = self.value_at_y(around_y, height);

        self.points_per_value =
            (self.points_per_value * factor).clamp(Self::MINIMUM_POINTS_PER_VALUE, Self::MAXIMUM_POINTS_PER_VALUE);
        self.middle_value = anchored - (height / 2.0 - around_y) / self.points_per_value;
    }
}
