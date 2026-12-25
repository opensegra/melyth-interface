use crate::ffi_host::melyth_engine::MelythEngine;
use glam::Vec2;
use melyth_action_values::operator_connection::choice::OperatorChoice;

use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

pub fn placed_cursor(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let mut placed = false;

    melyth.with_session(place.view, |view, session| {
        placed = view.place_cursor(session, pixel, Default::default());
    });

    placed
}
