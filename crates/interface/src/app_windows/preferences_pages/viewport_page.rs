use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const OBJECT_INFO_PATH: &str = "viewport.object_info";
pub const VIEW_NAME_PATH: &str = "viewport.view_name";
pub const SHOWS_PLAYBACK_FPS_PATH: &str = "viewport.shows_playback_fps";
pub const PLAYBACK_FPS_SAMPLES_PATH: &str = "viewport.playback_fps_samples";
pub const GIZMO_SIZE_PATH: &str = "viewport.gizmo_size";
pub const LOOKDEV_SPHERE_SIZE_PATH: &str = "viewport.lookdev_sphere_size";
pub const AXES_TYPE_PATH: &str = "viewport.axes_type";
pub const SHOWS_SIMPLE_AXES_PATH: &str = "viewport.shows_simple_axes";
pub const SHOWS_NAVIGATION_GIZMO_PATH: &str = "viewport.shows_navigation_gizmo";
pub const SIMPLE_AXES_SIZE_PATH: &str = "viewport.simple_axes_size";
pub const SIMPLE_AXES_BRIGHTNESS_PATH: &str = "viewport.simple_axes_brightness";
pub const NAVIGATE_GIZMO_SIZE_PATH: &str = "viewport.navigate_gizmo_size";
pub const ANTI_ALIASING_PATH: &str = "viewport.anti_aliasing";
pub const OVERLAY_SMOOTH_WIRE_PATH: &str = "viewport.smooth_wires_overlay";
pub const EDIT_MODE_SMOOTH_WIRE_PATH: &str = "viewport.smooth_wires_edit_mode";
pub const TEXTURE_LIMIT_PATH: &str = "viewport.limit_size";
pub const ANISOTROPIC_FILTER_PATH: &str = "viewport.anisotropic_filtering";

const VIEWPORT_FORM: &str = include_str!("../../../data/interface/forms/preferences_viewport.tsv");

pub fn viewport_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(VIEWPORT_FORM, snapshot)
}
