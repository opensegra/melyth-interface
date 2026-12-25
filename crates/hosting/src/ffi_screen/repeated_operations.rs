use melyth_actions::interface::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_operators::select_core::engine::engine_reads::EngineReads;

use crate::ffi_host::melyth_engine::MelythEngine;

fn active_part(melyth: &MelythEngine) -> Option<u64> {
    melyth.engine.published_snapshot().project().selection().active.map(|part| part.0)
}

fn ran_again(melyth: &mut MelythEngine, repeat: InterfaceAction) -> bool {
    let ran = melyth.engine.start_or_apply_action(Action::Interface(repeat)).is_ok();

    if ran {
        melyth.note_unpublished_change();
    }

    ran
}

pub fn repeated_last_operation(melyth: &mut MelythEngine) -> bool {
    let part = active_part(melyth);

    ran_again(melyth, InterfaceAction::RepeatLast { part })
}

pub fn repeated_recent_operation(melyth: &mut MelythEngine, index: usize) -> bool {
    let part = active_part(melyth);

    ran_again(melyth, InterfaceAction::RepeatHistory { index, part })
}
