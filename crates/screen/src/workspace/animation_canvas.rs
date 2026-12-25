use std::ops::RangeInclusive;
use std::sync::atomic::{AtomicU64, Ordering};

use melyth_action_values::screen_rect::{ScreenPoint, ScreenSize};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::workspace::frame_view::ScreenFrameView;
use crate::workspace::value_view::ValueView;

static NEXT_REQUEST_ID: AtomicU64 = AtomicU64::new(1);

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
pub enum HorizontalAxis {
    Frames,
    Values,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct CanvasClick {
    pub frame: f64,
    pub curve_value: f64,
    pub y: f64,
    pub points_per_value: f64,
    pub points_per_frame: f64,
    pub extend: bool,
    pub column: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(rename_all = "snake_case")]
pub struct CanvasBox {
    pub frames: RangeInclusive<f64>,
    pub values: RangeInclusive<f64>,
    pub rows: RangeInclusive<f64>,
    pub extend: bool,
    pub deselect: bool,
}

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
pub enum LassoPhase {
    Began,
    Moved,
    Ended,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(rename_all = "snake_case")]
pub struct CanvasView {
    pub frames: ScreenFrameView,
    pub values: ValueView,
    pub size: ScreenSize,
}

impl CanvasView {
    pub fn new(frames: ScreenFrameView, values: ValueView, size: ScreenSize) -> Self {
        Self { frames, values, size }
    }

    pub fn point(&self, frame: f64, shown_value: f64) -> ScreenPoint {
        ScreenPoint::new(self.frames.x_of(frame), self.values.y_of(shown_value, self.size.height))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(rename_all = "snake_case")]
pub struct CanvasViewRequest {
    pub id: u64,
    pub frames: Option<RangeInclusive<f64>>,
    pub values: Option<RangeInclusive<f64>>,
    pub centre_frame: Option<f64>,
    pub exact_frames: Option<ScreenFrameView>,
    pub exact_range: Option<RangeInclusive<f64>>,
    pub zoom: Option<f64>,
    pub zooms_to_border: bool,
}

impl Default for CanvasViewRequest {
    fn default() -> Self {
        Self {
            id: NEXT_REQUEST_ID.fetch_add(1, Ordering::Relaxed),
            frames: None,
            values: None,
            centre_frame: None,
            exact_frames: None,
            exact_range: None,
            zoom: None,
            zooms_to_border: false,
        }
    }
}
