use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const SEARCH_BY_PATH: &str = "keymap.search_by";
pub const QUERY_PATH: &str = "keymap.query";
pub const FILTERING_PATH: &str = "keymap.filtering";
pub const HAS_OVERRIDES_PATH: &str = "keymap.has_overrides";
pub const PRESET_PATH: &str = "keymap.preset";
pub const SHOWS_PREFERENCES_PATH: &str = "keymap.shows_preferences";
pub const PREFERENCES_LIST: &str = "keymap.preferences";
pub const ARRIVING_PREFERENCES_LIST: &str = "keymap.arriving_preferences";
pub const SECTIONS_LIST: &str = "keymap.sections";
pub const BINDINGS_LIST_PREFIX: &str = "keymap.bindings.";
pub const ACTIVE_PATH_PREFIX: &str = "keymap.active.";
pub const RECORD_OPERATOR_PREFIX: &str = "keymap.record.";
pub const RESET_OPERATOR_PREFIX: &str = "keymap.reset.";
pub const REMOVE_OPERATOR_PREFIX: &str = "keymap.remove.";
pub const EXPANDED_PATH_PREFIX: &str = "keymap.expanded.";
pub const OPEN_OPERATOR_PREFIX: &str = "keymap.open.";
pub const ITEM_MENU_POPUP: &str = "keymap.item_menu";

pub static KEYMAP_CONTEXT_POPUPS: [(&str, &str); 2] =
    [(ACTIVE_PATH_PREFIX, ITEM_MENU_POPUP), (RECORD_OPERATOR_PREFIX, ITEM_MENU_POPUP)];
pub static KEYMAP_LIVE_TEXT: [&str; 1] = [QUERY_PATH];

const KEYMAP_FORM: &str = include_str!("../../../data/interface/forms/preferences_keymap.tsv");

pub fn keymap_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(KEYMAP_FORM, snapshot)
}
