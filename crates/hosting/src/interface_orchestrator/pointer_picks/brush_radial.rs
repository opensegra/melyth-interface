use crate::ffi_host::melyth_engine::MelythEngine;
use glam::Vec2;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_interface_orchestrator::ffi_view::view_brush_radial::radial_target_of;

use crate::interface_orchestrator::modal_transform::next_gesture;
use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

pub fn began_brush_radial(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let Some(target) = radial_target_of(|word| variant.names(word)) else {
        return false;
    };

    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let gesture = next_gesture();
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_brush_radial(session, target, pixel, gesture);
    });

    began
}
