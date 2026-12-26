use std::collections::BTreeSet;

use melyth_action_values::asset_catalog::weak_reference::{AssetLibraryType, AssetWeakReference};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::popup::shelf_view::ShelfView;

pub const ALL_SHELF_LIBRARIES: &str = "all";
pub const LOCAL_SHELF_LIBRARY: &str = "local";
pub const ESSENTIALS_SHELF_LIBRARY: &str = "essentials";
pub const ONLINE_SHELF_LIBRARY: &str = "online";

fn enabled_by_default() -> bool {
    true
}

fn preview_by_default() -> f32 {
    64.0
}

fn library_by_default() -> String {
    ALL_SHELF_LIBRARIES.to_owned()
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
    #[serde(default)]
    pub asset: Option<AssetWeakReference>,
}

impl ShelfEntry {
    pub fn is_in_library(&self, library: &str) -> bool {
        if library == ALL_SHELF_LIBRARIES {
            return true;
        }

        let Some(asset) = &self.asset else { return library == ESSENTIALS_SHELF_LIBRARY };

        match library {
            LOCAL_SHELF_LIBRARY => asset.asset_library_type == AssetLibraryType::Local,
            ESSENTIALS_SHELF_LIBRARY => asset.asset_library_type == AssetLibraryType::Essentials,
            ONLINE_SHELF_LIBRARY => asset.asset_library_type == AssetLibraryType::OnlineEssentials,
            named => asset.asset_library_type == AssetLibraryType::Custom && asset.asset_library_identifier == named,
        }
    }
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
    pub fn list_assets(&mut self, listed: Vec<ShelfEntry>) {
        let catalogs: BTreeSet<String> = self
            .catalogs
            .drain(..)
            .chain(listed.iter().map(|entry| entry.catalog.clone()))
            .filter(|catalog| !catalog.is_empty())
            .collect();

        self.catalogs = catalogs.into_iter().collect();
        self.entries.extend(listed);

        for library in &mut self.libraries {
            library.arrives = None;
        }
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(library: Option<(AssetLibraryType, &str)>) -> ShelfEntry {
        ShelfEntry {
            name: "Fist".to_owned(),
            icon: "ACTION".to_owned(),
            catalog: "Hands".to_owned(),
            picture: None,
            enabled: true,
            tooltip: None,
            drag_payload: None,
            asset: library.map(|(asset_library_type, identifier)| AssetWeakReference {
                asset_library_type,
                asset_library_identifier: identifier.to_owned(),
                relative_asset_identifier: "Action/Fist".to_owned(),
            }),
        }
    }

    #[test]
    fn every_library_shows_its_own_assets_and_all_libraries_show_every_one() {
        let cases = [
            (entry(None), ESSENTIALS_SHELF_LIBRARY),
            (entry(Some((AssetLibraryType::Local, ""))), LOCAL_SHELF_LIBRARY),
            (entry(Some((AssetLibraryType::OnlineEssentials, ""))), ONLINE_SHELF_LIBRARY),
            (entry(Some((AssetLibraryType::Custom, "Studio"))), "Studio"),
        ];

        for (listed, own) in &cases {
            assert!(listed.is_in_library(ALL_SHELF_LIBRARIES));

            for (_, library) in &cases {
                assert_eq!(listed.is_in_library(library), library == own, "{own} in {library}");
            }
        }
    }
}
