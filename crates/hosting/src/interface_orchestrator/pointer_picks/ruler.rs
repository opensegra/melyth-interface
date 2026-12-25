use crate::ffi_host::melyth_engine::MelythEngine;
use glam::Vec2;
use melyth_action_values::operator_connection::choice::OperatorChoice;

use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

pub fn added_ruler(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_ruler(session, pixel, Default::default(), true);
    });

    began
}

pub fn removed_ruler(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut removed = false;

    melyth.with_session(place.view, |view, session| {
        removed = view.remove_active_ruler(session).unwrap_or(false);
    });

    removed
}
