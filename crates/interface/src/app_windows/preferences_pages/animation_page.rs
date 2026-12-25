use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const GRID_SPACING_PATH: &str = "animation.minimum_grid_spacing";
pub const TIMECODE_STYLE_PATH: &str = "animation.timecode_style";
pub const ZOOM_TO_FRAME_TYPE_PATH: &str = "animation.zoom_to_frame_type";
pub const SHOWS_ZOOM_SECONDS_PATH: &str = "animation.shows_zoom_seconds";
pub const SHOWS_ZOOM_KEYFRAMES_PATH: &str = "animation.shows_zoom_keyframes";
pub const ZOOM_SECONDS_PATH: &str = "animation.zoom_seconds";
pub const ZOOM_KEYFRAMES_PATH: &str = "animation.zoom_keyframes";
pub const ALLOW_NEGATIVE_FRAMES_PATH: &str = "animation.allow_negative_frames";
pub const KEY_LOCATION_PATH: &str = "animation.key_location";
pub const KEY_ROTATION_PATH: &str = "animation.key_rotation";
pub const KEY_SCALE_PATH: &str = "animation.key_scale";
pub const VISUAL_KEYING_PATH: &str = "animation.visual_keying";
pub const AUTO_KEYING_PATH: &str = "animation.enable_in_new_scenes";
pub const NEW_SMOOTHING_PATH: &str = "animation.default_smoothing_mode";
pub const NEW_INTERPOLATION_PATH: &str = "animation.default_interpolation";
pub const NEW_HANDLES_PATH: &str = "animation.default_handles";
pub const XYZ_TO_RGB_PATH: &str = "animation.xyz_to_rgb";
pub const CHANNEL_GROUP_COLOURS_PATH: &str = "animation.channel_group_colors";
pub const HIGH_QUALITY_CURVES_PATH: &str = "animation.use_high_quality_display";

const ANIMATION_FORM: &str = include_str!("../../../data/interface/forms/preferences_animation.tsv");

pub fn animation_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(ANIMATION_FORM, snapshot)
}
