use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const WELCOME_WINDOW: &str = "welcome";
pub const TEMPLATES_LIST: &str = "welcome.templates";
pub const RECENT_LIST: &str = "welcome.recent";
pub const CAN_RECOVER_PATH: &str = "welcome.can_recover";
pub const NEW_GENERAL_OPERATOR: &str = "welcome.new.general";
pub const OPEN_OPERATOR: &str = "welcome.open";
pub const RECOVER_OPERATOR: &str = "welcome.recover";

const WELCOME_FORM: &str = include_str!("../../../data/interface/forms/dialog_welcome.tsv");

pub fn welcome_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(WELCOME_FORM, snapshot)
}
