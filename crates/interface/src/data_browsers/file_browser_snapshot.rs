use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::data_browsers::asset_browser_settings::AssetBrowserSettings;
use crate::hit_path::drag_payload::DraggedAsset;
use melyth_interface_draw::draw_list::PictureId;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BrowserKind {
    #[default]
    Files,
    Assets,
}

impl BrowserKind {
    pub fn browse_mode(self) -> &'static str {
        match self {
            BrowserKind::Files => "FILES",
            BrowserKind::Assets => "ASSETS",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BrowserDisplayMode {
    #[default]
    VerticalList,
    HorizontalList,
    Thumbnails,
}

impl BrowserDisplayMode {
    pub const ALL: [BrowserDisplayMode; 3] =
        [BrowserDisplayMode::VerticalList, BrowserDisplayMode::HorizontalList, BrowserDisplayMode::Thumbnails];

    pub fn identifier(self) -> &'static str {
        match self {
            BrowserDisplayMode::VerticalList => "LIST_VERTICAL",
            BrowserDisplayMode::HorizontalList => "LIST_HORIZONTAL",
            BrowserDisplayMode::Thumbnails => "THUMBNAIL",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            BrowserDisplayMode::VerticalList => "Vertical List",
            BrowserDisplayMode::HorizontalList => "Horizontal List",
            BrowserDisplayMode::Thumbnails => "Thumbnails",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            BrowserDisplayMode::VerticalList => "LONGDISPLAY",
            BrowserDisplayMode::HorizontalList => "SHORTDISPLAY",
            BrowserDisplayMode::Thumbnails => "IMGDISPLAY",
        }
    }

    pub fn of_identifier(identifier: &str) -> Option<BrowserDisplayMode> {
        BrowserDisplayMode::ALL.into_iter().find(|mode| mode.identifier() == identifier)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BrowserSortColumn {
    #[default]
    Name,
    Extension,
    Modified,
    Size,
    AssetCatalog,
}

impl BrowserSortColumn {
    pub const ALL: [BrowserSortColumn; 4] =
        [BrowserSortColumn::Name, BrowserSortColumn::Extension, BrowserSortColumn::Modified, BrowserSortColumn::Size];

    const OF_ASSETS: [BrowserSortColumn; 2] = [BrowserSortColumn::Name, BrowserSortColumn::AssetCatalog];

    pub fn listed_for(kind: BrowserKind) -> &'static [BrowserSortColumn] {
        match kind {
            BrowserKind::Files => &BrowserSortColumn::ALL,
            BrowserKind::Assets => &BrowserSortColumn::OF_ASSETS,
        }
    }

    pub fn identifier(self) -> &'static str {
        match self {
            BrowserSortColumn::Name => "FILE_SORT_ALPHA",
            BrowserSortColumn::Extension => "FILE_SORT_EXTENSION",
            BrowserSortColumn::Modified => "FILE_SORT_TIME",
            BrowserSortColumn::Size => "FILE_SORT_SIZE",
            BrowserSortColumn::AssetCatalog => "ASSET_CATALOG",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            BrowserSortColumn::Name => "Name",
            BrowserSortColumn::Extension => "Extension",
            BrowserSortColumn::Modified => "Modified Date",
            BrowserSortColumn::Size => "Size",
            BrowserSortColumn::AssetCatalog => "Asset Catalog",
        }
    }

    pub fn of_identifier(identifier: &str) -> Option<BrowserSortColumn> {
        BrowserSortColumn::ALL
            .into_iter()
            .chain([BrowserSortColumn::AssetCatalog])
            .find(|sort| sort.identifier() == identifier)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrowserChoice {
    pub identifier: String,
    pub title: String,
    pub arrives: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrowserKindFilter {
    pub identifier: String,
    pub title: String,
    pub icon: String,
    pub shown: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrowserPlace {
    pub title: String,
    pub icon: String,
    pub path: String,
    pub current: bool,
    pub enabled: bool,
    pub depth: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrowserPlaceSection {
    pub title: String,
    pub places: Vec<BrowserPlace>,
    pub adds_bookmark: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BrowserEntry {
    pub path: String,
    pub name: String,
    pub icon: String,
    pub is_directory: bool,
    pub is_hidden: bool,
    pub size_text: String,
    pub date_text: String,
    pub tooltip: String,
    pub selected: bool,
    pub thumbnail: Option<PictureId>,
    pub dragged: Option<Arc<DraggedAsset>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BrowserPrompt {
    CreateDirectory { path: String },
    Problem { message: String },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileSelectBar {
    pub action_title: String,
    pub filename: String,
    pub names_file: bool,
    pub overwrites: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorFlagShown {
    pub path: String,
    pub label: String,
    pub tooltip: String,
    pub shown: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileFormatShown {
    pub form_id: &'static str,
    pub values: AppWindowSnapshot,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorPanelShown {
    pub title: String,
    pub flags: Vec<OperatorFlagShown>,
    pub format: Option<FileFormatShown>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetMetadataField {
    pub identifier: String,
    pub label: String,
    pub text: String,
    pub editable: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetImportShown {
    pub prefers_own_method: bool,
    pub method: String,
    pub methods: Vec<BrowserChoice>,
    pub method_is_editable: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetTagShown {
    pub name: String,
    pub active: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetCatalogueShown {
    pub identifier: String,
    pub simple_name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetDetails {
    pub name: String,
    pub name_is_editable: bool,
    pub source_path: String,
    pub is_local: bool,
    pub is_online: bool,
    pub fields: Vec<AssetMetadataField>,
    pub import: Option<AssetImportShown>,
    pub preview: Option<PictureId>,
    pub kind_icon: String,
    pub catalogue: Option<AssetCatalogueShown>,
    pub tags: Vec<AssetTagShown>,
    pub import_expanded: bool,
    pub preview_expanded: bool,
    pub tags_expanded: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileBrowserSnapshot {
    pub kind: BrowserKind,
    pub directory: String,
    pub search: String,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub can_go_up: bool,
    pub display_mode: BrowserDisplayMode,
    pub thumbnail_points: f32,
    pub recursion: String,
    pub recursions: Vec<BrowserChoice>,
    pub sort: BrowserSortColumn,
    pub reversed: bool,
    pub shows_size: bool,
    pub shows_date: bool,
    pub filters_files: bool,
    pub shows_hidden: bool,
    pub kind_filters: Vec<BrowserKindFilter>,
    pub shows_places: bool,
    pub shows_path_bar: bool,
    pub places: Vec<BrowserPlaceSection>,
    pub entries: Vec<BrowserEntry>,
    pub active: Option<usize>,
    pub renaming: Option<usize>,
    pub opens_folders_on_single_click: bool,
    pub prompt: Option<BrowserPrompt>,
    pub empty_note: String,
    pub unavailable_note: Option<String>,
    pub select: Option<FileSelectBar>,
    pub operator_panel: Option<OperatorPanelShown>,
    pub libraries: Vec<BrowserChoice>,
    pub library: String,
    pub library_is_editable: bool,
    pub warning: Option<String>,
    pub browses_library: bool,
    pub filters_data_blocks: bool,
    pub shows_assets_only: bool,
    pub data_block_filters: Vec<BrowserKindFilter>,
    pub shows_asset_details: bool,
    pub asset_details: Option<AssetDetails>,
    pub asset_settings: AssetBrowserSettings,
    pub links_assets: bool,
}

impl FileBrowserSnapshot {
    pub fn shows_bar_row(&self) -> bool {
        self.shows_path_bar && self.kind == BrowserKind::Files
    }
}
