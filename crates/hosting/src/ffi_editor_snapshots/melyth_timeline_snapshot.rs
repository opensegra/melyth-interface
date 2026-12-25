use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::timeline::melyth_timeline_snapshot::timeline_action_of;
use melyth_interface::timeline::timeline_operators::TimelineOperation;

pub fn apply_timeline_operation(melyth: &mut MelythEngine, operation: TimelineOperation) -> bool {
    let Some(action) = timeline_action_of(&*melyth.engine.published_snapshot(), operation) else { return false };

    melyth.engine.start_or_apply_action(action).is_ok()
}
