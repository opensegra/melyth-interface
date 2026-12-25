use crate::ffi_host::melyth_engine::MelythEngine;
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

    let press = outliner_menu_press(&melyth.engine.published_snapshot(), &pick, row, view, area);

    match press {
        OutlinerMenuPress::Outcome(outcome) => outcome,
        OutlinerMenuPress::Plan(plan) => applied(melyth.engine.perform_press_plan(plan)),
        OutlinerMenuPress::Walk { plan, reveal } => {
            if !melyth.engine.perform_press_plan(plan) {
                return applied(false);
            }

            melyth.note_unpublished_change();

            OutlinerReplyOutcome::Area(reveal)
        }
    }
}
