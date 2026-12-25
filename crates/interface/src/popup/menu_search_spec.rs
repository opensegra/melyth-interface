use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::popup::menu_list_spec::MenuRow;

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct MenuSearchSpec {
    pub rows: Vec<MenuRow>,
    #[serde(default)]
    pub typed: String,
    #[serde(default)]
    pub recent: Vec<String>,
}
