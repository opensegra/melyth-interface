use melyth_action_values::operator_connection::OperatorId;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const TAGS_HEADING: &str = "Show Tags";
pub const TAGS_ARRIVAL: &str = "L10 (#157)";
pub const SEARCH_PATH: &str = "extensions.search";
pub const TYPE_FILTER_PATH: &str = "extensions.type";
pub const USE_FILTER_PATH: &str = "extensions.use_filter";
pub const ALLOW_ONLINE_PATH: &str = "extensions.allow_online";
pub const ONLINE_HANDLED_PATH: &str = "extensions.online_access_handled";
pub const REPOSITORIES_LIST: &str = "extensions.repositories";
pub const PACKAGES_LIST: &str = "extensions.packages";
pub const REPOSITORY_ACTIVE_PATH_PREFIX: &str = "extensions.repository_active.";
pub const REPOSITORY_ENABLED_PATH_PREFIX: &str = "extensions.repository_enabled.";
pub const REPOSITORY_REMOTE_PATH_PREFIX: &str = "extensions.repository_remote.";
pub const REPOSITORY_UNUSABLE_PATH_PREFIX: &str = "extensions.repository_unusable.";
pub const REPOSITORY_ACTIVATE_OPERATOR_PREFIX: &str = "extensions.repository_activate.";
pub const REMOTE_URL_PATH: &str = "extensions.remote_url";
pub const USE_ACCESS_TOKEN_PATH: &str = "extensions.use_access_token";
pub const ACCESS_TOKEN_PATH: &str = "extensions.access_token";
pub const SYNC_ON_STARTUP_PATH: &str = "extensions.use_sync_on_startup";
pub const USE_CUSTOM_DIRECTORY_PATH: &str = "extensions.use_custom_directory";
pub const CUSTOM_DIRECTORY_PATH: &str = "extensions.custom_directory";
pub const DIRECTORY_PATH: &str = "extensions.directory";
pub const CLEANS_FILES_PATH: &str = "extensions.cleans_files_after_install";
pub const SOURCE_PATH: &str = "extensions.source";
pub const MODULE_PATH: &str = "extensions.module";
pub const ACTIVE_REPOSITORY_PATH: &str = "extensions.has_active_repository";
pub const ACTIVE_REMOTE_PATH: &str = "extensions.active_repository_is_remote";
pub const ADD_REMOTE_OPERATOR: &str = "extensions.repository_add_remote";
pub const REMOVE_REPOSITORY_OPERATOR: &str = "extensions.repository_remove";
pub const REMOVE_REPOSITORY_FILES_OPERATOR: &str = "extensions.repository_remove_with_files";
pub const ALLOW_ONLINE_OPERATOR: &str = OperatorId::EXTENSIONS_USERPREF_ALLOW_ONLINE.idname();
pub const CONTINUE_OFFLINE_OPERATOR: &str = "extensions.continue_offline";
pub const PACKAGE_INSTALL_OPERATOR_PREFIX: &str = "extensions.package_install.";
pub const PACKAGE_UNINSTALL_OPERATOR_PREFIX: &str = "extensions.package_uninstall.";
pub const PACKAGE_SHOWN_PATH_PREFIX: &str = "extensions.package_shown.";
pub const PACKAGE_INSTALLED_PATH_PREFIX: &str = "extensions.package_installed.";
pub const PACKAGE_OUTDATED_PATH_PREFIX: &str = "extensions.package_outdated.";
pub const SEARCH_ICON: &str = "VIEWZOOM";
pub const FILTER_ICON: &str = "FILTER";
pub const ADD_ICON: &str = "ADD";
pub const REMOVE_ICON: &str = "REMOVE";
pub const ALERT_ICON: &str = "ERROR";
pub const LOCKED_ICON: &str = "LOCKED";
pub const UNLOCKED_ICON: &str = "UNLOCKED";
pub const REFRESH_ICON: &str = "FILE_REFRESH";
pub const CHECKMARK_ICON: &str = "CHECKMARK";
pub const ENABLED_ICON: &str = "CHECKBOX_HLT";
pub const DISABLED_ICON: &str = "CHECKBOX_DEHLT";
pub const HIDDEN_ICON: &str = "RIGHTARROW";

const GET_EXTENSIONS_FORM: &str = include_str!("../../../data/interface/forms/preferences_get_extensions.tsv");

pub fn get_extensions_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(GET_EXTENSIONS_FORM, snapshot)
}
