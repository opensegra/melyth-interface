use melyth_action_values::screen_rect::{RectEdge, ScreenPoint, ScreenRect};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use melyth_screen_values::screen_layout::area_node::SplitAxis;
use melyth_screen_values::screen_layout::screen_metrics::{HEADER_POINTS, ICON_RAIL_WIDTH_POINTS};

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct AreaSplitPreview {
    pub area: i64,
    pub axis: SplitAxis,
    pub fraction: f64,
    pub is_allowed: bool,
}

impl AreaSplitPreview {
    pub const SNAP_DIVISIONS: f64 = 12.0;

    pub fn halves(&self, frame: ScreenRect) -> [ScreenRect; 2] {
        let side_by_side = self.axis == SplitAxis::SideBySide;
        let edge = if side_by_side { RectEdge::MinX } else { RectEdge::MinY };
        let length = if side_by_side { frame.width } else { frame.height };
        let (first, second) = frame.divided(length * self.fraction, edge);

        [first, second]
    }

    pub fn at(point: ScreenPoint, frame: ScreenRect, area: i64, axis: SplitAxis, snaps: bool) -> AreaSplitPreview {
        let side_by_side = axis == SplitAxis::SideBySide;
        let length = if side_by_side { frame.width } else { frame.height };
        let travel = if side_by_side { point.x - frame.min_x() } else { point.y - frame.min_y() };
        let smallest = if side_by_side { ICON_RAIL_WIDTH_POINTS } else { HEADER_POINTS };
        let is_allowed = length >= 2.0 * smallest;
        let bounded = (travel / length.max(1.0)).max(smallest / length.max(1.0)).min(1.0 - smallest / length.max(1.0));
        let fraction = if snaps { (bounded * Self::SNAP_DIVISIONS).round() / Self::SNAP_DIVISIONS } else { bounded };

        AreaSplitPreview { area, axis, fraction, is_allowed }
    }
}
