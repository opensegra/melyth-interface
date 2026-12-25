use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::popup::popup_painter::UNIT_POINTS;

pub const CELLS_PER_ROW: usize = 8;
pub const PADDING_SHARE: f32 = 0.3;
pub const PREVIEW_ICON_SCALE: f32 = 3.0;
const LABEL_HEIGHT_SHARE: f32 = 1.0;

fn scale_by_default() -> f32 {
    PREVIEW_ICON_SCALE
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct IconGridCell {
    pub identifier: String,
    pub label: String,
    pub picture: u64,
    #[serde(default)]
    pub arrives: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct IconGridSpec {
    pub cells: Vec<IconGridCell>,
    #[serde(default)]
    pub chosen: Option<String>,
    #[serde(default = "scale_by_default")]
    pub icon_scale: f32,
    #[serde(default)]
    pub shows_labels: bool,
}

impl IconGridSpec {
    pub fn cell_width_points(&self) -> f32 {
        UNIT_POINTS * self.icon_scale
    }

    pub fn cell_height_points(&self) -> f32 {
        UNIT_POINTS * (self.icon_scale + if self.shows_labels { LABEL_HEIGHT_SHARE } else { 0.0 })
    }

    pub fn padding_points(&self) -> f32 {
        PADDING_SHARE * UNIT_POINTS
    }

    pub fn column_count(&self) -> usize {
        self.cells.len().clamp(1, CELLS_PER_ROW)
    }

    pub fn row_count(&self) -> usize {
        self.cells.len().div_ceil(CELLS_PER_ROW).max(1)
    }
}
