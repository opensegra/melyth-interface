use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::hit_path::hit_list::WidgetStates;
use melyth_interface::panels::panel_row::RegionLayout;
use melyth_interface::tree::kept_region::KeptRegion;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionProperties {
    pub layout: RegionLayout,
    pub values: HashMap<String, ShownValue>,
    pub states: WidgetStates,
    pub scroll_y_points: f32,
    pub kept: std::cell::RefCell<KeptRegion>,
}
