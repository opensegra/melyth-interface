use glam::Vec2;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

pub fn sampled_color(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let merged = variant.names(ChoiceWord::Merged);
    let mut sampled = false;

    melyth.with_session(place.view, |view, session| {
        sampled = view.sample_color_at(session, pixel, merged);
    });

    sampled
}
