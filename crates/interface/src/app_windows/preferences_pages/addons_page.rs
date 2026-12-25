use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const TAGS_HEADING: &str = "Show Tags";
pub const TAGS_ARRIVAL: &str = "L10 (#157)";
pub const ADDONS_LIST: &str = "addons.installed";
pub const DUPLICATE_ADDONS_LIST: &str = "addons.duplicates";
pub const MISSING_ADDONS_LIST: &str = "addons.missing";
pub const OFFICIAL_SUPPORT_PATH: &str = "addons.support_official";
pub const COMMUNITY_SUPPORT_PATH: &str = "addons.support_community";
pub const TESTING_SUPPORT_PATH: &str = "addons.support_testing";
pub const ENABLED_ONLY_PATH: &str = "addons.enabled_only";
pub const CATEGORY_FILTER_PATH: &str = "addons.category_filter";
pub const SEARCH_PATH: &str = "addons.search";
pub const PYTHON_MISSING_PATH: &str = "addons.python_missing";
pub const PYTHON_REASON_TEXT: &str = "addons.python_reason";
pub const EXPANDED_PATH_PREFIX: &str = "addons.expanded.";
pub const SUPPORT_TEXT_PREFIX: &str = "addons.support.";
pub const DESCRIPTION_TEXT_PREFIX: &str = "addons.description.";
pub const LOCATION_TEXT_PREFIX: &str = "addons.location.";
pub const FILE_TEXT_PREFIX: &str = "addons.file.";
pub const AUTHOR_TEXT_PREFIX: &str = "addons.author.";
pub const VERSION_TEXT_PREFIX: &str = "addons.version.";
pub const WARNING_TEXT_PREFIX: &str = "addons.warning.";
pub const DOCUMENTATION_PATH_PREFIX: &str = "addons.has_documentation.";
pub const TRACKER_PATH_PREFIX: &str = "addons.has_tracker.";
pub const USER_ADDON_PATH_PREFIX: &str = "addons.is_user_addon.";
pub const INSTALL_OPERATOR: &str = "addons.install";
pub const REFRESH_OPERATOR: &str = "addons.refresh";
pub const INSTALL_PYTHON_OPERATOR: &str = "addons.install_python";
pub const EXPAND_OPERATOR_PREFIX: &str = "addons.expand.";
pub const ENABLE_OPERATOR_PREFIX: &str = "addons.enable.";
pub const DISABLE_OPERATOR_PREFIX: &str = "addons.disable.";
pub const REMOVE_OPERATOR_PREFIX: &str = "addons.remove.";
pub const DOCUMENTATION_OPERATOR_PREFIX: &str = "addons.documentation.";
pub const TRACKER_OPERATOR_PREFIX: &str = "addons.tracker.";
pub const FIRST_FOLDER_OPERATOR_PREFIX: &str = "addons.duplicate_first_folder.";
pub const SECOND_FOLDER_OPERATOR_PREFIX: &str = "addons.duplicate_second_folder.";
pub const SECOND_FILE_TEXT_PREFIX: &str = "addons.duplicate_second_file.";
pub const REMOVE_ICON: &str = "CANCEL";
pub const ALERT_ICON: &str = "ERROR";
pub const EXPANDED_ICON: &str = "DISCLOSURE_TRI_DOWN";
pub const COLLAPSED_ICON: &str = "DISCLOSURE_TRI_RIGHT";
pub const ENABLED_ICON: &str = "CHECKBOX_HLT";
pub const DISABLED_ICON: &str = "CHECKBOX_DEHLT";
pub const REFRESH_ICON: &str = "FILE_REFRESH";
pub const SEARCH_ICON: &str = "VIEWZOOM";
pub const COMMUNITY_SUPPORT: &str = "Community";

const ADDONS_FORM: &str = include_str!("../../../data/interface/forms/preferences_addons.tsv");

pub fn addons_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(ADDONS_FORM, snapshot)
}
