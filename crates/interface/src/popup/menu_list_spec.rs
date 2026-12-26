use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::region_event::KeyModifiers;
use crate::panels::shown_condition::Condition;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const ROW_HEIGHT_POINTS: f32 = 20.0;
const MINIMUM_WIDTH_UNITS: f32 = 9.0;
pub const MINIMUM_WIDTH_POINTS: f32 = MINIMUM_WIDTH_UNITS * ROW_HEIGHT_POINTS;

fn enabled_by_default() -> bool {
    true
}

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct KeyChord {
    pub key: String,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub control: bool,
    #[serde(default)]
    pub option: bool,
    #[serde(default)]
    pub command: bool,
}

impl KeyChord {
    pub fn matches(&self, key: &str, modifiers: KeyModifiers) -> bool {
        self.key.eq_ignore_ascii_case(key)
            && self.shift == modifiers.shift
            && self.control == modifiers.control
            && self.option == modifiers.option
            && self.command == modifiers.command
    }
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum MenuSearchStart {
    Space,
    Letters,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct MenuRow {
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub shortcut: Option<String>,
    #[serde(default)]
    pub chord: Option<KeyChord>,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
    #[serde(default)]
    pub checked: Option<bool>,
    #[serde(default)]
    pub one_of_many: bool,
    #[serde(default)]
    pub starts_group: bool,
    #[serde(default)]
    pub arrives: Option<String>,
    #[serde(default)]
    pub tooltip: Option<String>,
    #[serde(default)]
    pub heading: bool,
    #[serde(default)]
    pub accelerator: Option<u32>,
    #[serde(default)]
    pub submenu: Vec<MenuRow>,
    #[serde(skip)]
    #[schemars(skip)]
    pub operation: Option<ChoiceMenuOperation>,
    #[serde(skip)]
    #[schemars(skip)]
    pub shown_when: Option<Condition>,
}

impl Default for MenuRow {
    fn default() -> Self {
        Self {
            key: String::new(),
            label: String::new(),
            icon: None,
            shortcut: None,
            chord: None,
            enabled: true,
            checked: None,
            one_of_many: false,
            starts_group: false,
            arrives: None,
            tooltip: None,
            heading: false,
            accelerator: None,
            submenu: Vec::new(),
            operation: None,
            shown_when: None,
        }
    }
}

impl MenuRow {
    pub fn is_choosable(&self) -> bool {
        !self.heading
    }

    pub fn opens_submenu(&self) -> bool {
        self.enabled && !self.submenu.is_empty()
    }
}

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct MenuListSpec {
    #[serde(default)]
    pub title: Option<String>,
    pub rows: Vec<MenuRow>,
    #[serde(default)]
    pub width_points: Option<f32>,
    #[serde(default)]
    pub opening_key: Option<String>,
    #[serde(default)]
    pub tap_seconds: f64,
    #[serde(default)]
    pub opened_seconds: f64,
    #[serde(default)]
    pub highlighted: Option<String>,
    #[serde(default)]
    pub precise_wheel: bool,
    #[serde(default)]
    pub search_start: Option<MenuSearchStart>,
    #[serde(default)]
    pub searched_menu: Option<String>,
    #[serde(default)]
    pub column_per_heading: bool,
    #[serde(default)]
    pub rows_scale_y: Option<f32>,
    #[serde(skip)]
    pub opened_as_submenu: bool,
    #[serde(skip)]
    pub opened_as_pulldown: bool,
    #[serde(skip)]
    pub minimum_width_points: f32,
    #[serde(skip)]
    pub early_rows: Vec<String>,
}

impl MenuListSpec {
    pub fn row_height_points(&self) -> f32 {
        ROW_HEIGHT_POINTS * self.rows_scale_y.unwrap_or(1.0)
    }
}
