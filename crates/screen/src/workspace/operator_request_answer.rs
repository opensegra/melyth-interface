use melyth_foundation::buffered_value::BufferedValue;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "kind", content = "answer", rename_all = "snake_case")]
pub enum OperatorRequestAnswer {
    Result(BufferedValue),
    Refused(String),
}
