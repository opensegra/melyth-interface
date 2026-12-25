use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_actions::operator_ids::Action;
use melyth_interface::top_bar::melyth_top_bar_snapshot::top_bar_action_of;
use melyth_interface::top_bar::top_bar_operation::TopBarOperation;

pub fn apply_top_bar_operation(melyth: &mut MelythEngine, operation: &TopBarOperation) -> bool {
    let Some(action) = top_bar_action_of(&*melyth.engine.published_snapshot(), operation) else { return false };

    melyth.engine.start_or_apply_action(Action::Data(action)).is_ok()
}
