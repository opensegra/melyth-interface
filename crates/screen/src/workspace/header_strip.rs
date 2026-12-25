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
pub struct StripVisibility {
    pub container_width: f64,
    pub content_width: f64,
    pub offset: f64,
}

impl StripVisibility {
    pub fn hidden_trailing(&self) -> f64 {
        self.content_width - self.container_width - self.offset
    }

    pub fn scrolled(offset: f64, points: f64, content_width: f64, container_width: f64) -> f64 {
        (offset + points).max(0.0).min((content_width - container_width).max(0.0))
    }
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct StripOverflow {
    pub container_width: f64,
    pub clips_leading: bool,
    pub clips_trailing: bool,
}

impl StripOverflow {
    pub fn new(visible: &StripVisibility) -> Self {
        Self {
            container_width: visible.container_width,
            clips_leading: visible.offset > 1.0,
            clips_trailing: visible.hidden_trailing() > 1.0,
        }
    }
}
