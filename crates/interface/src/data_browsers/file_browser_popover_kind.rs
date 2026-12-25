pub const DISPLAY_SETTINGS_POPUP: &str = "file_browser.display_settings";

pub const FILTER_SETTINGS_POPUP: &str = "file_browser.filter_settings";

const DECLARED_WIDTH_UNITS: f32 = 10.0;

const DISPLAY_SETTINGS_PANEL: &str = "FILEBROWSER_PT_display";

const FILTER_SETTINGS_PANEL: &str = "FILEBROWSER_PT_filter";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileBrowserPopover {
    DisplaySettings,
    FilterSettings,
}

impl FileBrowserPopover {
    pub fn popup_id(self) -> &'static str {
        match self {
            FileBrowserPopover::DisplaySettings => DISPLAY_SETTINGS_POPUP,
            FileBrowserPopover::FilterSettings => FILTER_SETTINGS_POPUP,
        }
    }

    pub fn panel_id(self) -> &'static str {
        match self {
            FileBrowserPopover::DisplaySettings => DISPLAY_SETTINGS_PANEL,
            FileBrowserPopover::FilterSettings => FILTER_SETTINGS_PANEL,
        }
    }

    pub fn width_units(self) -> f32 {
        match self {
            FileBrowserPopover::DisplaySettings | FileBrowserPopover::FilterSettings => DECLARED_WIDTH_UNITS,
        }
    }
}
