use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct ShownPanel {
    pub id: String,
    pub parent: Option<String>,
    pub is_closed_at_first: bool,
}
