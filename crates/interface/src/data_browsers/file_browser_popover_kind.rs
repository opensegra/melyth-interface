pub const DISPLAY_SETTINGS_POPUP: &str = "file_browser.display_settings";

pub const FILTER_SETTINGS_POPUP: &str = "file_browser.filter_settings";

pub const ASSET_DISPLAY_POPUP: &str = "asset_browser.display_settings";

pub const ASSET_FILTER_POPUP: &str = "asset_browser.filter_settings";

pub const ASSET_IMPORT_POPUP: &str = "asset_browser.import_settings";

const DECLARED_WIDTH_UNITS: f32 = 10.0;

const DISPLAY_SETTINGS_PANEL: &str = "FILEBROWSER_PT_display";

const FILTER_SETTINGS_PANEL: &str = "FILEBROWSER_PT_filter";

const ASSET_DISPLAY_PANEL: &str = "ASSETBROWSER_PT_display";

const ASSET_FILTER_PANEL: &str = "ASSETBROWSER_PT_filter";

const ASSET_IMPORT_PANEL: &str = "ASSETBROWSER_PT_import_settings";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileBrowserPopover {
    DisplaySettings,
    FilterSettings,
    AssetDisplay,
    AssetFilter,
    AssetImport,
}

impl FileBrowserPopover {
    pub fn popup_id(self) -> &'static str {
        match self {
            FileBrowserPopover::DisplaySettings => DISPLAY_SETTINGS_POPUP,
            FileBrowserPopover::FilterSettings => FILTER_SETTINGS_POPUP,
            FileBrowserPopover::AssetDisplay => ASSET_DISPLAY_POPUP,
            FileBrowserPopover::AssetFilter => ASSET_FILTER_POPUP,
            FileBrowserPopover::AssetImport => ASSET_IMPORT_POPUP,
        }
    }

    pub fn panel_id(self) -> &'static str {
        match self {
            FileBrowserPopover::DisplaySettings => DISPLAY_SETTINGS_PANEL,
            FileBrowserPopover::FilterSettings => FILTER_SETTINGS_PANEL,
            FileBrowserPopover::AssetDisplay => ASSET_DISPLAY_PANEL,
            FileBrowserPopover::AssetFilter => ASSET_FILTER_PANEL,
            FileBrowserPopover::AssetImport => ASSET_IMPORT_PANEL,
        }
    }

    pub fn width_units(self) -> f32 {
        DECLARED_WIDTH_UNITS
    }

    pub fn shows_assets(self) -> bool {
        matches!(
            self,
            FileBrowserPopover::AssetDisplay | FileBrowserPopover::AssetFilter | FileBrowserPopover::AssetImport
        )
    }

    pub fn splits_properties(self) -> bool {
        !matches!(self, FileBrowserPopover::FilterSettings | FileBrowserPopover::AssetFilter)
    }
}
