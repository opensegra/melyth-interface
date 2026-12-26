use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::file_select_actions::{asked_library_relocate, asked_linked_block_relocate};
use melyth_action_values::operator_connection::operator_call::{OperatorCall, OperatorOutcome};
use melyth_actions::outliner_view::outliner_settings::OutlinerViewRequest;
use melyth_interface::outliner::outliner_menu_commands::applied;
use melyth_interface::outliner::outliner_menu_press::{OutlinerMenuPress, outliner_menu_press};
use melyth_interface::outliner::outliner_outcome::OutlinerReplyOutcome;
use melyth_interface::outliner::outliner_pick::OutlinerPick;

pub fn apply_menu_pick(
    melyth: &mut MelythEngine,
    operation: &str,
    row: Option<&str>,
    view: &OutlinerViewRequest,
    area: &str,
) -> OutlinerReplyOutcome {
    let Some(pick) = OutlinerPick::parse_pick(operation) else { return applied(false) };

    let press = outliner_menu_press(&*melyth.engine.published_snapshot(), &pick, row, view, area);

    match press {
        OutlinerMenuPress::Outcome(outcome) => outcome,
        OutlinerMenuPress::Plan(plan) => applied(melyth.engine.perform_press_plan(plan)),
        OutlinerMenuPress::Operator { operator, named } => {
            let call = OperatorCall { values: &named, ..OperatorCall::default() };

            applied(melyth.engine.perform_operator(operator, &call) == OperatorOutcome::Performed)
        }
        OutlinerMenuPress::RelocateLibrary { library, filepath } => {
            asked_library_relocate(melyth, library, &filepath);

            applied(true)
        }
        OutlinerMenuPress::RelocateLinkedBlock { target, filepath } => {
            asked_linked_block_relocate(melyth, target, &filepath);

            applied(true)
        }
        OutlinerMenuPress::Walk { plan, reveal } => {
            if !melyth.engine.perform_press_plan(plan) {
                return applied(false);
            }

            melyth.note_unpublished_change();

            OutlinerReplyOutcome::Area(reveal)
        }
    }
}
