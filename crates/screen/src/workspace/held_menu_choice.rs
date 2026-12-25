use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(tag = "kind", content = "reason", rename_all = "snake_case")]
pub enum HeldMenuChoice {
    Chosen,
    Refused(String),
}
