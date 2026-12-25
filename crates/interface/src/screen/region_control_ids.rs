use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

use crate::layout::region_frame::RegionType;

pub const VISIBLE_TAB_PREFIX: &str = "space_data.show_properties_";

const REGION_TOGGLE_PREFIX: &str = "screen.region_toggle.";
const REGION_FLIP_PREFIX: &str = "screen.region_flip.";

pub fn region_toggle_control_id(region: RegionType) -> String {
    format!("{REGION_TOGGLE_PREFIX}{}", region.reference_name())
}

pub fn region_flip_control_id(region: RegionType) -> String {
    format!("{REGION_FLIP_PREFIX}{}", region.reference_name())
}

pub fn visible_tab_control_id(tab: PropertiesTab) -> String {
    format!("{VISIBLE_TAB_PREFIX}{}", tab.id())
}
