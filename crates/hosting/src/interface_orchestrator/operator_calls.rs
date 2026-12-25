use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::keymap::pressed_binding::prepare_pressed_bindings;
use melyth_action_values::operator_connection::operator_call::{OperatorCall, OperatorOutcome};
use melyth_engine::operator_connection::OperatorIdRules;
use melyth_action_values::operator_connection::operator_place::OperatorPlace;
use melyth_interface::operations::interface_operators::ROWS;
use melyth_interface::operations::operator_routes::OperatorHost;
use melyth_interface::operations::place_modifiers::key_modifiers_of;
use melyth_interface::screen::bound_presses::prepare_bound_presses;
use melyth_interface::screen::melyth_screen_keymap_runs::prepare_keymap_runs;
use melyth_screen_values::screen_layout::toolbar_popup_keys::ToolbarPopupKeys;

use crate::interface_orchestrator::view_operator_table::{
    perform_view_operator, prepare_view_operators, view_operator_of, view_operators,
};
use crate::interface_orchestrator::view_operators::{OperatorRouting, PointerPlace};
use melyth_interface::operations::interface_operators::interface_operator_of;

pub fn prepare_operators(host: OperatorHost) {
    prepare_view_operators();
    prepare_pressed_bindings();
    prepare_keymap_runs();
    ToolbarPopupKeys::prepare();
    prepare_bound_presses();

    let interface_performed: Vec<OperatorId> = ROWS
        .iter()
        .map(|row| row.id)
        .chain(view_operators().iter().flat_map(|rows| rows.iter().map(|row| row.id)))
        .collect();

    crate::operator_connector::prepare_operators(host, &interface_performed);
}

pub fn perform(melyth: &mut MelythEngine, id: OperatorId, call: &OperatorCall<'_>) -> OperatorOutcome {
    if !crate::operator_connector::performed_by_melyth(id) {
        return OperatorOutcome::NoPerformer(id.side());
    }

    if let Some(row) = interface_operator_of(id) {
        return match (row.run)() {
            true => OperatorOutcome::Performed,
            false => OperatorOutcome::NotApplied,
        };
    }

    match perform_view_operator(melyth, id, call.choice, pointer_of(&call.place)) {
        OperatorRouting::Ran | OperatorRouting::RanPassingThrough => OperatorOutcome::Performed,
        OperatorRouting::Refused => OperatorOutcome::NotApplied,
        OperatorRouting::NotAViewOperator | OperatorRouting::WantsAPointerInAView => {
            crate::operator_connector::perform(melyth, id, call)
        }
    }
}

pub fn knows(id: OperatorId, call: &OperatorCall<'_>) -> bool {
    let a_view_operator = crate::operator_connector::performed_by_melyth(id)
        && (view_operator_of(id, call.choice).is_some() || interface_operator_of(id).is_some());

    a_view_operator || crate::operator_connector::knows(id, call)
}

fn pointer_of(place: &OperatorPlace) -> Option<PointerPlace> {
    let (view, (x, y)) = (place.view?, place.pixel?);

    Some(PointerPlace {
        view,
        pixel: (x as u32, y as u32),
        has_motion: false,
        modifiers: key_modifiers_of(place.modifiers),
    })
}
