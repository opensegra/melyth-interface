use glam::Vec2;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_interface::region::annotation_canvas::annotate_mode_of;
use melyth_interface::view_state::annotate_options::annotate_options_of;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

pub fn began_annotation(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let mode = annotate_mode_of(variant);
    let options = annotate_options_of(&melyth.active_tool.values);
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        view.begin_annotation(session, mode, options, pixel);
        began = true;
    });

    began
}
