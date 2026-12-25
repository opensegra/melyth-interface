use crate::ffi_host::melyth_engine::MelythEngine;
use glam::Vec2;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;

use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

pub fn began_knife(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let only_selected = variant.names(ChoiceWord::OnlySelected);
    let occlude_geometry = !variant.names(ChoiceWord::NoUseOccludeGeometry);
    let waits_for_input = !variant.names(ChoiceWord::NoWaitForInput);
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_knife_from_variant(session, pixel, only_selected, occlude_geometry, waits_for_input);
    });

    began
}
