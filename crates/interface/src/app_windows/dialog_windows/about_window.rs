use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const ABOUT_WINDOW: &str = "about";
pub const VERSION_LINE_TEXT: &str = "about.version_line";
pub const COPIED_PATH: &str = "about.copied";
pub const COPY_VERSION_OPERATOR: &str = "about.copy_version";
pub const APP_ICON_PICTURE: u64 = 1;

const ABOUT_FORM: &str = include_str!("../../../data/interface/forms/dialog_about.tsv");

pub fn about_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(ABOUT_FORM, snapshot)
}
