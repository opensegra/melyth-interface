use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const INTERFACE_STYLE_PATH: &str = "interface.style";
pub const ICON_SET_PATH: &str = "interface.icon_set";
pub const SPLASH_SCREEN_PATH: &str = "interface.splash_screen";
pub const DEVELOPER_EXTRAS_PATH: &str = "interface.developer_extras";
pub const USER_TOOLTIPS_PATH: &str = "interface.user_tooltips";
pub const OPERATOR_TOOLTIPS_PATH: &str = "interface.operator_tooltips";
pub const CYCLES_DEBUG_PATH: &str = "interface.cycles_debug";
pub const SORT_BY_RECENT_PATH: &str = "interface.sort_by_most_recent";
pub const SHOW_HIDDEN_PATH: &str = "interface.show_hidden";
pub const REGION_OVERLAP_PATH: &str = "interface.region_overlap";
pub const CORNER_HANDLES_PATH: &str = "interface.corner_handles";
pub const NUMBER_ARROWS_PATH: &str = "interface.numeric_input_arrows";
pub const NAVIGATION_CONTROLS_PATH: &str = "interface.navigation_controls";
pub const BORDER_WIDTH_PATH: &str = "interface.border_width";
pub const COLOUR_PICKER_PATH: &str = "interface.color_picker_type";
pub const HEADER_POSITION_PATH: &str = "interface.header_position";
pub const FACTOR_DISPLAY_PATH: &str = "interface.factor_display_type";
pub const RENDER_IN_PATH: &str = "interface.render_in";

pub const COLOUR_PICKERS: [(&str, &str); 5] = [
    ("CIRCLE_HSV", "Circle (HSV)"),
    ("CIRCLE_HSL", "Circle (HSL)"),
    ("SQUARE_SV", "Square (SV + H)"),
    ("SQUARE_HS", "Square (HS + V)"),
    ("SQUARE_HV", "Square (HV + S)"),
];

pub const HEADER_POSITIONS: [(&str, &str); 3] = [("NONE", "Keep Existing"), ("TOP", "Top"), ("BOTTOM", "Bottom")];

pub const FACTOR_DISPLAYS: [(&str, &str); 2] = [("FACTOR", "Factor"), ("PERCENTAGE", "Percentage")];
pub const OPEN_ON_HOVER_PATH: &str = "interface.open_on_mouse_over";
pub const CLOSE_ON_LEAVE_PATH: &str = "interface.menu_close_leave";
pub const TOP_LEVEL_DELAY_PATH: &str = "interface.top_level";
pub const PIE_ANIMATION_PATH: &str = "interface.animation_timeout";
pub const PIE_TAP_PATH: &str = "interface.tap_key_timeout";
pub const PIE_RECENTRE_PATH: &str = "interface.recenter_timeout";
pub const PIE_RADIUS_PATH: &str = "interface.radius";
pub const PIE_THRESHOLD_PATH: &str = "interface.threshold";
pub const PIE_CONFIRM_PATH: &str = "interface.confirm_threshold";
pub const LANGUAGE_PATH: &str = "interface.language";
pub const DATE_FORMAT_PATH: &str = "interface.date_format";
pub const TIME_FORMAT_PATH: &str = "interface.time_format";

const INTERFACE_FORM: &str = include_str!("../../../data/interface/forms/preferences_interface.tsv");

pub fn interface_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(INTERFACE_FORM, snapshot)
}
