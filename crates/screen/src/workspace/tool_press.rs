use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use melyth_action_values::screen_rect::ScreenPoint;

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct ToolPress {
    pub start_point: ScreenPoint,
    pub start_seconds: f64,
}

impl ToolPress {
    pub const HOLD_SECONDS: f64 = 0.2;
}
