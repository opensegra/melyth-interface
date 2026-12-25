use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_outliner::melyth_outliner_snapshot::outliner_menu_commands::apply_menu_pick;
use crate::ffi_outliner::melyth_outliner_snapshot::outliner_only_commands::drop_outliner_selection;
use melyth_interface::outliner::outliner_operator::OutlinerOperator;
use melyth_interface::outliner::outliner_outcome::{OutlinerReplyOutcome, saved_view_of};
use melyth_interface::outliner::outliner_press_plans::{OutlinerPress, outliner_operator_press};
use melyth_interface::outliner::outliner_view_request::view_request_of;
use melyth_interface::outliner::outliner_view_state::OutlinerViewState;
pub fn apply_typed_outliner_operator(
    melyth: &mut MelythEngine,
    operator: OutlinerOperator,
    state: &OutlinerViewState,
    area: &str,
) -> OutlinerReplyOutcome {
    match operator {
        OutlinerOperator::OpenClose { .. } | OutlinerOperator::RefreshView => {
            OutlinerReplyOutcome::SaveView(saved_view_of(state))
        }
        OutlinerOperator::MenuPick { operation, row } => {
            apply_menu_pick(melyth, &operation, row.as_deref(), &view_request_of(state), area)
        }
        operator => OutlinerReplyOutcome::Applied(apply_engine_operator(melyth, operator, state, area)),
    }
}

fn apply_engine_operator(
    melyth: &mut MelythEngine,
    operator: OutlinerOperator,
    state: &OutlinerViewState,
    area: &str,
) -> bool {
    let view = view_request_of(state);
    let press = outliner_operator_press(&*melyth.engine.published_snapshot(), operator, &view, area);

    match press {
        OutlinerPress::Plan(plan) => melyth.engine.perform_press_plan(plan),
        OutlinerPress::DropOwnSelection(drop) => drop_outliner_selection(melyth, area, &view, drop),
    }
}
