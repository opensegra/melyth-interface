use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;

use crate::interface_orchestrator::view_operators::{ViewOperator, ViewOperatorPlace};

pub const ROWS: &[ViewOperator] = &[
    ViewOperator { id: OperatorId::VIEW3D_WALK, choice: "", run: began_walk },
    ViewOperator { id: OperatorId::VIEW3D_FLY, choice: "", run: began_fly },
    ViewOperator { id: OperatorId::VIEW3D_NAVIGATE, choice: "", run: began_navigation },
    ViewOperator {
        id: OperatorId::VIEW3D_VR_LOCATION_SCOUTING_CAPTURE_REVIEW,
        choice: "",
        run: toggled_capture_review,
    },
];

fn began_first_person(melyth: &mut MelythEngine, place: ViewOperatorPlace, flies: bool) -> bool {
    let mut began = false;

    melyth.with_session_remembering(place.view, |view, session, memory| {
        began = view.begin_first_person(session, flies, Default::default(), memory).is_ok();
    });

    began
}

fn began_walk(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_first_person(melyth, place, false)
}

fn began_fly(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_first_person(melyth, place, true)
}

fn began_navigation(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    began_first_person(melyth, place, false)
}

fn toggled_capture_review(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut toggled = false;

    melyth.with_session(place.view, |view, session| {
        toggled = view.toggle_capture_review(session);
    });

    toggled
}

#[cfg(test)]
mod tests {
    use crate::interface_orchestrator::view_operator_table::find_view_operator;
    use melyth_action_values::operator_connection::OperatorId;

    #[test]
    fn view_settings_rows_resolve_their_operator_ids() {
        for id in [
            OperatorId::VIEW3D_WALK.idname(),
            OperatorId::VIEW3D_FLY.idname(),
            OperatorId::VIEW3D_NAVIGATE.idname(),
            OperatorId::VIEW3D_VR_LOCATION_SCOUTING_CAPTURE_REVIEW.idname(),
        ] {
            let found = find_view_operator(id);

            assert!(found.is_some(), "missing {id}");
        }
    }
}
