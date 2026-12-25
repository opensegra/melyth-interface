use std::collections::{BTreeMap, BTreeSet};

use melyth_interface::view_state::screen_entry::ScreenEntry;

pub struct ChildWindow {
    pub entry: ScreenEntry,
    pub icons: BTreeSet<String>,
}

#[derive(Default)]
pub struct ChildWindows {
    pub open: BTreeMap<i64, ChildWindow>,
    pub opened_count: i64,
}
