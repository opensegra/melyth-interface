use melyth_screen_values::screen_geometry::area_frame::{AreaFrame, rect_of};
use melyth_action_values::screen_rect::ScreenRect;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use melyth_screen_values::screen_layout::area_docking::{CornerIntent, rect_edge_of};
use melyth_screen_values::screen_layout::area_node::SplitAxis;

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum CornerTip {
    JoinAreas,
    MoveAreaHere,
    ReplaceThisArea,
    DuplicateAreaIntoNewWindow,
    SwapAreas,
}

impl CornerTip {
    pub fn title(self) -> &'static str {
        match self {
            CornerTip::JoinAreas => "Join Areas",
            CornerTip::MoveAreaHere => "Move area here",
            CornerTip::ReplaceThisArea => "Replace this area",
            CornerTip::DuplicateAreaIntoNewWindow => "Duplicate Area into New Window",
            CornerTip::SwapAreas => "Swap Areas",
        }
    }
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct CornerPreview {
    pub outline: ScreenRect,
    pub closing: Option<ScreenRect>,
    pub line: Option<ScreenRect>,
    pub tip: Option<CornerTip>,
}

impl CornerPreview {
    pub fn new(
        outline: ScreenRect,
        closing: Option<ScreenRect>,
        line: Option<ScreenRect>,
        tip: Option<CornerTip>,
    ) -> Self {
        Self { outline, closing, line, tip }
    }

    pub fn of(intent: CornerIntent, source: i64, frames: &[AreaFrame]) -> Option<CornerPreview> {
        let own = rect_of(frames, source)?;

        match intent {
            CornerIntent::Split { axis, fraction, .. } => {
                let line = if axis == SplitAxis::SideBySide {
                    ScreenRect::new(own.min_x() + own.width * fraction, own.min_y(), 0.0, own.height)
                } else {
                    ScreenRect::new(own.min_x(), own.min_y() + own.height * fraction, own.width, 0.0)
                };

                Some(CornerPreview::new(own, None, Some(line), None))
            }
            CornerIntent::Join { target } => rect_of(frames, target)
                .map(|rect| CornerPreview::new(own.union(rect), Some(rect), None, Some(CornerTip::JoinAreas))),
            CornerIntent::Dock { target, side, fraction } => rect_of(frames, target).map(|rect| {
                let along = if side.axis() == SplitAxis::SideBySide { rect.width } else { rect.height };
                let (slice, _) = rect.divided(along * fraction, rect_edge_of(side));

                CornerPreview::new(slice, Some(own), None, Some(CornerTip::MoveAreaHere))
            }),
            CornerIntent::Replace { target } => rect_of(frames, target)
                .map(|rect| CornerPreview::new(rect, Some(own), None, Some(CornerTip::ReplaceThisArea))),
            CornerIntent::DuplicateIntoNewWindow => {
                Some(CornerPreview::new(own, None, None, Some(CornerTip::DuplicateAreaIntoNewWindow)))
            }
            CornerIntent::Swap { target } => rect_of(frames, target)
                .map(|rect| CornerPreview::new(own.union(rect), Some(rect), None, Some(CornerTip::SwapAreas))),
        }
    }
}
