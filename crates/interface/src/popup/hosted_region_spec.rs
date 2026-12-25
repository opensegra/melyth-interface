use crate::popup::hosted_key::HostedKey;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct HostedRegionSpec {
    #[serde(skip)]
    #[schemars(skip)]
    pub host: Option<HostedKey>,
    pub width_points: f32,
    pub height_points: f32,
}
