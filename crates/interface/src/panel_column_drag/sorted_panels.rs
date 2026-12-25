use crate::panel_column_drag::PanelColumnDrag;
use crate::panels::panel_row::RegionLayout;
use melyth_foundation::data_block_store::ranks_of;

pub fn sort_panels(layout: &mut RegionLayout, drag: &PanelColumnDrag) {
    if drag.order().is_empty() {
        return;
    }

    let generated: Vec<String> = layout.panels.iter().map(|panel| panel.id.clone()).collect();
    let wanted = drag.arranged(&generated);

    let wanted_ranks = ranks_of(wanted.iter().cloned());

    layout.panels.sort_by_key(|panel| wanted_ranks.get(&panel.id).copied().unwrap_or(usize::MAX));
}
