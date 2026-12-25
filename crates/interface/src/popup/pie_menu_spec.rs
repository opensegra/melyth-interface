use crate::hit_path::menu_choice::ChoiceMenuOperation;
use melyth_screen_values::screen_geometry::pie_menu::PieDirection;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

fn enabled_by_default() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct PieAccelerator {
    pub key: String,
    pub offset: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct PieEntry {
    pub direction: PieDirection,
    pub key: String,
    pub title: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub arrives: Option<String>,
    #[serde(default)]
    pub accelerator: Option<PieAccelerator>,
    #[serde(default)]
    pub on: bool,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
    #[serde(skip)]
    #[schemars(skip)]
    pub operation: Option<ChoiceMenuOperation>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct PieMenuSpec {
    pub title: String,
    pub items: Vec<PieEntry>,
    pub radius_points: f32,
    pub threshold_points: f32,
    #[serde(default)]
    pub confirm_points: f32,
    pub tap_seconds: f64,
    #[serde(default)]
    pub recentre_seconds: f64,
    #[serde(default)]
    pub opening_key: Option<String>,
    #[serde(default)]
    pub opened_seconds: f64,
    #[serde(default)]
    pub unfold_seconds: f64,
}
