use glam::Vec2;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_interface_orchestrator::shape_edit::StrokeShape;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::interface_orchestrator::modal_transform::next_gesture;
use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

pub fn began_shape(melyth: &mut MelythEngine, place: ViewOperatorPlace, shape: StrokeShape) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let mut began = false;

    melyth.with_session(place.view, |view, session| began = view.begin_shape_edit(session, shape, pixel));

    began
}

pub fn began_interpolation(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let use_selection = variant.names(ChoiceWord::UseSelection);
    let gesture = next_gesture();
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_interpolation_drag(session, use_selection, gesture);
    });

    if began {
        melyth.note_unpublished_change();
    }

    began
}
