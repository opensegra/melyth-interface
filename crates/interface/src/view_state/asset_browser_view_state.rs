use crate::data_browsers::asset_browser_settings::AssetBrowserSettings;
use crate::data_browsers::file_browser_snapshot::{BrowserDisplayMode, BrowserSortColumn};
use melyth_action_values::asset_catalog::active_asset_browser::BrowsedAsset;
use melyth_action_values::asset_catalog::data_block::AssetDataBlock;
use melyth_action_values::document::preview_subject::PreviewSubject;
use melyth_foundation::file_browser_view::file_selection::FileSelection;
use melyth_interface_draw::draw_list::PictureId;
use std::collections::BTreeSet;

pub const ALL_LIBRARIES: &str = "ALL";

pub const ALL_CATALOGUES: &str = "ALL";

pub const ASSET_THUMBNAIL_POINTS: f32 = 96.0;

#[derive(Clone, Debug, PartialEq)]
pub struct AssetBrowserViewState {
    pub library: String,
    pub catalogue: String,
    pub search: String,
    pub display_mode: BrowserDisplayMode,
    pub thumbnail_points: f32,
    pub sort: BrowserSortColumn,
    pub settings: AssetBrowserSettings,
    pub shows_places: bool,
    pub toggled_details: BTreeSet<String>,
    pub shows_catalogue_details: bool,
    pub active_block: Option<AssetDataBlock>,
    pub active_asset: Option<BrowsedAsset>,
    pub selection: FileSelection,
    pub listed_keys: Vec<String>,
    pub preview_sources: Vec<(PictureId, PreviewSubject)>,
    pub next_picture: u64,
}

impl Default for AssetBrowserViewState {
    fn default() -> Self {
        Self::new()
    }
}

impl AssetBrowserViewState {
    pub fn new() -> Self {
        Self {
            library: ALL_LIBRARIES.to_owned(),
            catalogue: ALL_CATALOGUES.to_owned(),
            search: String::new(),
            display_mode: BrowserDisplayMode::Thumbnails,
            thumbnail_points: ASSET_THUMBNAIL_POINTS,
            sort: BrowserSortColumn::AssetCatalog,
            settings: AssetBrowserSettings::default(),
            shows_places: true,
            toggled_details: BTreeSet::new(),
            shows_catalogue_details: false,
            active_block: None,
            active_asset: None,
            selection: FileSelection::new(),
            listed_keys: Vec::new(),
            preview_sources: Vec::new(),
            next_picture: 1,
        }
    }

    pub fn follow_listing(&mut self, keys: Vec<String>) {
        self.selection.follow(&self.listed_keys, &keys);
        self.listed_keys = keys;
    }
}
