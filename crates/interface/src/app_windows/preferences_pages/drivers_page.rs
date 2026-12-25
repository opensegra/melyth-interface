use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const DRIVERS_LIST: &str = "drivers.list";
pub const REFRESH_OPERATOR: &str = "drivers.refresh";
pub const STATE_TEXT_PREFIX: &str = "drivers.state.";
pub const VERSION_TEXT_PREFIX: &str = "drivers.version.";
pub const LOCATION_TEXT_PREFIX: &str = "drivers.location.";
pub const LICENCE_TEXT_PREFIX: &str = "drivers.licence.";
pub const SOURCE_URL_PATH_PREFIX: &str = "drivers.source_url.";
pub const CONFIRMING_PATH_PREFIX: &str = "drivers.confirming.";
pub const LOCATED_PATH_PREFIX: &str = "drivers.located.";
pub const MELYTH_COPY_PATH_PREFIX: &str = "drivers.melyth_copy.";
pub const PINNED_PATH_PREFIX: &str = "drivers.pinned.";
pub const INSTALL_OPERATOR_PREFIX: &str = "drivers.install.";
pub const INSTALL_CONFIRMED_OPERATOR_PREFIX: &str = "drivers.install_confirmed.";
pub const INSTALL_CANCELLED_OPERATOR_PREFIX: &str = "drivers.install_cancelled.";
pub const LOCATE_OPERATOR_PREFIX: &str = "drivers.locate.";
pub const REMOVE_OPERATOR_PREFIX: &str = "drivers.remove.";
pub const UNINSTALL_OPERATOR_PREFIX: &str = "drivers.uninstall.";
pub const INSTRUCTIONS_OPERATOR_PREFIX: &str = "drivers.instructions.";

const DRIVERS_FORM: &str = include_str!("../../../data/interface/forms/preferences_drivers.tsv");

pub fn drivers_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(DRIVERS_FORM, snapshot)
}
