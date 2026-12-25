use std::collections::BTreeMap;

use melyth_interface::view_state::screen_entry::ScreenEntry;

use super::icon_supply::SuppliedIcons;

pub struct ChildWindow {
    pub entry: ScreenEntry,
    pub icons: SuppliedIcons,
}

#[derive(Default)]
pub struct ChildWindows {
    pub open: BTreeMap<i64, ChildWindow>,
    pub opened_count: i64,
}
