use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::app_windows::preferences_pages::ndof_page::ndof_page_layout;
use crate::panels::panel_row::RegionLayout;

pub const EMULATES_THREE_BUTTONS_PATH: &str = "input.emulate_3_button_mouse";
pub const EMULATION_MODIFIER_PATH: &str = "input.emulate_3_button_modifier";
pub const CONTINUOUS_GRAB_PATH: &str = "input.continuous_grab";
pub const RELEASE_CONFIRMS_PATH: &str = "input.release_confirms";
pub const DOUBLE_CLICK_PATH: &str = "input.double_click_speed";
pub const MOUSE_DRAG_THRESHOLD_PATH: &str = "input.mouse_drag_threshold";
pub const TABLET_DRAG_THRESHOLD_PATH: &str = "input.tablet_drag_threshold";
pub const MOVE_THRESHOLD_PATH: &str = "input.motion_threshold";
pub const OPTION_MODIFIER: &str = "ALT";

const INPUT_FORM: &str = include_str!("../../../data/interface/forms/preferences_input.tsv");

pub fn input_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    let mut layout = form_of_table(INPUT_FORM, snapshot);

    layout.panels.extend(ndof_page_layout(snapshot).panels);

    layout
}
