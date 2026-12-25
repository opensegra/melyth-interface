use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_actions::outliner_view::outliner_settings::OutlinerViewRequest;
use melyth_interface::outliner::outliner_press_plans::{
    OwnSelectionDrop, own_selection_drop_activation, own_selection_drop_plan,
};

pub fn drop_outliner_selection(
    melyth: &mut MelythEngine,
    area: &str,
    view: &OutlinerViewRequest,
    drop: OwnSelectionDrop,
) -> bool {
    let activation = own_selection_drop_activation(&*melyth.engine.published_snapshot(), area, view, &drop);

    if let Some(activation) = activation
        && !melyth.engine.perform_press_plan(activation)
    {
        return false;
    }

    let plan = own_selection_drop_plan(&*melyth.engine.published_snapshot(), area, view, drop);

    melyth.engine.perform_press_plan(plan)
}
