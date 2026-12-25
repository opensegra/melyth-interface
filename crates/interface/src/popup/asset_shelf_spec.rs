use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::popup::shelf_view::ShelfView;

fn enabled_by_default() -> bool {
    true
}

fn preview_by_default() -> f32 {
    64.0
}

fn library_by_default() -> String {
    "all".to_owned()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct ShelfEntry {
    pub name: String,
    pub icon: String,
    pub catalog: String,
    #[serde(default)]
    pub picture: Option<u64>,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
    #[serde(default)]
    pub tooltip: Option<String>,
    #[serde(default)]
    pub drag_payload: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct ShelfLibrary {
    pub identifier: String,
    pub label: String,
    #[serde(default)]
    pub arrives: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct AssetShelfSpec {
    pub entries: Vec<ShelfEntry>,
    pub catalogs: Vec<String>,
    #[serde(default)]
    pub libraries: Vec<ShelfLibrary>,
    #[serde(default = "library_by_default")]
    pub library: String,
    #[serde(default)]
    pub hidden_catalogs: Vec<String>,
    #[serde(default)]
    pub tab: String,
    #[serde(default = "preview_by_default")]
    pub preview_points: f32,
    #[serde(default)]
    pub shows_names: bool,
    #[serde(default)]
    pub chosen: Option<String>,
    pub width_points: f32,
    pub height_points: f32,
    #[serde(default)]
    pub docked: bool,
    #[serde(default)]
    pub shelf: Option<String>,
}

impl AssetShelfSpec {
    pub fn view(&self) -> ShelfView {
        ShelfView {
            library: self.library.clone(),
            tab: self.tab.clone(),
            hidden_catalogs: self.hidden_catalogs.clone(),
            preview_points: self.preview_points,
            shows_names: self.shows_names,
        }
    }

    pub fn adopt_view(&mut self, view: &ShelfView) {
        self.library = view.library.clone();
        self.tab = view.tab.clone();
        self.hidden_catalogs = view.hidden_catalogs.clone();
        self.preview_points = view.preview_points;
        self.shows_names = view.shows_names;
    }
}
