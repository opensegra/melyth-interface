use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const MODE_PATH: &str = "ndof.navigation_mode";
pub const LOCK_HORIZON_PATH: &str = "ndof.lock_horizon";
pub const SHOWS_ORBIT_AXIS_PATH: &str = "ndof.show_orbit_axis";
pub const TRANSLATION_SENSITIVITY_PATH: &str = "ndof.pan_sensitivity";
pub const ROTATION_SENSITIVITY_PATH: &str = "ndof.orbit_sensitivity";

const NDOF_FORM: &str = include_str!("../../../data/interface/forms/preferences_ndof.tsv");

pub fn ndof_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(NDOF_FORM, snapshot)
}
