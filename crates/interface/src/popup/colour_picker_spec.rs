use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum PickerMode {
    #[default]
    Hsv,
    Rgb,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct ColourPickerSpec {
    pub control_id: String,
    pub colour: [f32; 4],
    #[serde(default)]
    pub has_alpha: bool,
    #[serde(default)]
    pub mode: PickerMode,
}
