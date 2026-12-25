use melyth_engine_session::snapshot_reads::SnapshotReads;
use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::viewport_chrome::melyth_viewport_suggestions_glue::{
    SCRIPT_UNDO_LABEL, is_script, suggested_steps_of,
};
use melyth_interface::viewport_chrome::suggested_steps::SuggestedSteps;

pub fn applied_suggested_step(melyth: &mut MelythEngine, index: usize) -> bool {
    let Some((_, suggested)) = melyth.next_steps.clone() else { return false };

    if is_script(&suggested) {
        let actions = suggested.steps.into_iter().map(|step| step.action).collect();

        return melyth.engine.apply_actions_as_one_step(actions, SCRIPT_UNDO_LABEL);
    }

    let Some(step) = suggested.steps.into_iter().nth(index) else { return false };

    melyth.engine.start_or_apply_action(step.action).is_ok()
}

pub fn next_steps_of(melyth: &mut MelythEngine) -> SuggestedSteps {
    let revision = melyth.engine.published_snapshot().project_revision();

    if melyth.next_steps.as_ref().map(|(held, _)| *held) != Some(revision) {
        let suggested = melyth.engine.next_steps();

        melyth.next_steps = suggested.map(|suggested| (revision, suggested));
    }

    melyth.next_steps.as_ref().map_or_else(SuggestedSteps::default, |(_, suggested)| suggested_steps_of(suggested))
}
