use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

const NAVIGATION_FORM: &str = include_str!("../../../data/interface/forms/preferences_navigation.tsv");

pub const ORBIT_METHOD_PATH: &str = "navigation.orbit_method";
pub const TURNTABLE: &str = "turntable";
pub const TRACKBALL: &str = "trackball";
pub const TURNTABLE_SENSITIVITY_PATH: &str = "navigation.turntable_sensitivity";
pub const TRACKBALL_SENSITIVITY_PATH: &str = "navigation.trackball_sensitivity";
pub const AUTO_PERSPECTIVE_PATH: &str = "navigation.auto_perspective";
pub const AUTO_DEPTH_PATH: &str = "navigation.auto_depth";
pub const SMOOTH_VIEW_PATH: &str = "navigation.smooth_view";
pub const ROTATION_ANGLE_PATH: &str = "navigation.rotation_angle";
pub const ZOOM_METHOD_PATH: &str = "navigation.zoom_method";
pub const ZOOM_AXIS_PATH: &str = "navigation.zoom_axis";
pub const VERTICAL: &str = "vertical";
pub const HORIZONTAL: &str = "horizontal";
pub const INVERT_WHEEL_ZOOM_PATH: &str = "navigation.invert_wheel_zoom_direction";
pub const ZOOM_TO_MOUSE_PATH: &str = "navigation.zoom_to_mouse_position";
pub const VIEW_NAVIGATION_PATH: &str = "navigation.view_navigation";
pub const WALKS_PATH: &str = "navigation.walks";
pub const WALK_SPEED_PATH: &str = "navigation.walk_speed";
pub const SPEED_FACTOR_PATH: &str = "navigation.speed_factor";
pub const VIEW_HEIGHT_PATH: &str = "navigation.view_height";
pub const JUMP_HEIGHT_PATH: &str = "navigation.jump_height";

pub fn navigation_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(NAVIGATION_FORM, snapshot)
}
