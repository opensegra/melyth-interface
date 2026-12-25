use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use melyth_screen_values::screen_layout::region_drag::RegionDrag;
use melyth_screen_values::screen_layout::screen_metrics::{COMPACT_SPACING_POINTS, ROOMY_SPACING_POINTS};

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct AssetShelfRows {
    pub tile_height: f64,
}

impl AssetShelfRows {
    pub const PADDING: f64 = COMPACT_SPACING_POINTS;
    pub const GAP: f64 = ROOMY_SPACING_POINTS;

    pub fn new(tile_height: f64) -> Self {
        Self { tile_height }
    }

    pub fn height(&self, rows: i64) -> f64 {
        let rows = rows.max(1) as f64;

        rows * self.tile_height + (rows - 1.0) * Self::GAP + 2.0 * Self::PADDING
    }

    pub fn rows_fitting_height(&self, height: f64) -> i64 {
        let row_step = self.tile_height + Self::GAP;
        let rows = ((height - 2.0 * Self::PADDING + Self::GAP) / row_step).round();

        (rows as i64).max(1)
    }

    pub fn drag(&self, start_rows: i64, starts_hidden: bool, maximum_height: f64) -> RegionDrag {
        let row_step = self.tile_height + Self::GAP;
        let most_rows = ((maximum_height - 2.0 * Self::PADDING + Self::GAP) / row_step).floor() as i64;
        let snap_sizes = (1..=most_rows.max(1)).map(|rows| self.height(rows)).collect();

        RegionDrag {
            start_size: self.height(start_rows),
            starts_hidden,
            maximum: maximum_height,
            collapse_size: RegionDrag::BOTTOM_COLLAPSE_SIZE,
            snap_sizes,
        }
    }
}
