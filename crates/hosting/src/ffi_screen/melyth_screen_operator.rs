use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::melyth_screen_commands::routed_outcome;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::RegionCommand;
use melyth_interface::screen::melyth_screen_operator::{OperatorRun, operator_area_of_screen};
use melyth_interface::screen::screen_reply::{AreaCommand, ScreenReply};
use melyth_interface::view_state::screen_entry::ScreenEntry;

pub fn ran_operator_in_area(
    melyth: &mut MelythEngine,
    entry: &mut ScreenEntry,
    area_id: i64,
    operation: &PressedOperation,
) -> Option<OperatorRun> {
    let family = entry.screen.shown_areas().by_id(area_id)?.region().family();
    let command = RegionCommand::RunOperator { operation: operation.clone() };
    let asked =
        ScreenReply { commands: vec![AreaCommand { area: area_id, family, command }], ..ScreenReply::default() };
    let outcome = routed_outcome(melyth, entry, &asked);
    let left_to_app = outcome.operator.as_ref().is_some_and(|(asked, _)| asked == operation);

    Some(OperatorRun { engine_changed: outcome.engine_changed, left_to_app })
}

pub fn ran_operator_in_screen(
    melyth: &mut MelythEngine,
    entry: &mut ScreenEntry,
    operation: &PressedOperation,
) -> Option<OperatorRun> {
    let area_id = operator_area_of_screen(&entry.screen)?;

    ran_operator_in_area(melyth, entry, area_id, operation)
}
