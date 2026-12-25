use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum ToolbarLayout {
    Icons,
    TwoColumns,
    Named,
}

impl ToolbarLayout {
    pub const TWO_COLUMNS_ABOVE: f64 = 80.0;
    pub const NAMES_ABOVE: f64 = 120.0;

    pub fn of_width(width: f64) -> Self {
        if width > Self::NAMES_ABOVE {
            Self::Named
        } else if width > Self::TWO_COLUMNS_ABOVE {
            Self::TwoColumns
        } else {
            Self::Icons
        }
    }
}
