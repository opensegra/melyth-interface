use melyth_action_values::screen_rect::ScreenPoint;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[schemars(description = "The last click point, to tell whether a new click moved past the move threshold.")]
pub struct ClickMotion {
    pub previous: Option<ScreenPoint>,
}

impl ClickMotion {
    pub fn has_moved(&mut self, point: ScreenPoint, move_threshold_points: f64) -> bool {
        let previous = self.previous.replace(point);

        previous
            .is_none_or(|previous| (point.x - previous.x).abs() + (point.y - previous.y).abs() > move_threshold_points)
    }
}
