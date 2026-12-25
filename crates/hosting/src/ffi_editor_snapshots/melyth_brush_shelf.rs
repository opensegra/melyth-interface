use melyth_interface::operations::shelf_pick::ShelfPick;
use melyth_interface::popup::shelf_view::ShelfView;

use crate::ffi_host::melyth_engine::HostedEngine;

pub fn apply_brush_shelf_command(engine: &mut HostedEngine, pick: &ShelfPick, view: &mut ShelfView) -> bool {
    if let ShelfPick::Brush(name) = pick {
        return engine.set_active_brush(name);
    }

    view.adopt(pick)
}
