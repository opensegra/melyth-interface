use std::sync::atomic::{AtomicU64, Ordering};

use crate::ffi_host::melyth_engine::MelythEngine;
use glam::Vec2;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;

use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

static NEXT_BEVEL_GESTURE: AtomicU64 = AtomicU64::new(3_000_000);

pub fn began_bevel(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let affects_vertices = variant.names(ChoiceWord::Vertices);
    let gesture = NEXT_BEVEL_GESTURE.fetch_add(1, Ordering::Relaxed);
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_bevel(session, pixel, gesture, affects_vertices);
    });

    began
}
