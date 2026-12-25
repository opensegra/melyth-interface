use crate::ffi_host::melyth_engine::MelythEngine;
use crate::operator_connector::select_in_view;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::operator_connection::operator_region::{ClickMode, ViewSelectCall};

use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

const CIRCLE_PICK_RADIUS_PIXELS: f32 = 25.0;

fn click_mode_of(variant: &OperatorChoice) -> ClickMode {
    if variant.names(ChoiceWord::Add) {
        return ClickMode::Extend;
    }
    if variant.names(ChoiceWord::Sub) {
        return ClickMode::Deselect;
    }

    ClickMode::Set
}

pub fn selected_region(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let call = ViewSelectCall::Circle {
        view: place.view,
        centre: [place.pixel.0, place.pixel.1],
        radius_pixels: CIRCLE_PICK_RADIUS_PIXELS,
        mode: click_mode_of(variant),
    };

    select_in_view(melyth, &call)
}
