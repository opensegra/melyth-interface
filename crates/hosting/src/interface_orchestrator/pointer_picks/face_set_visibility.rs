use glam::Vec2;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::sculpt_paint::sculpt_choices::FaceSetVisibilityChange;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

fn visibility_change_of(variant: &OperatorChoice) -> FaceSetVisibilityChange {
    if variant.names(ChoiceWord::HideActive) {
        return FaceSetVisibilityChange::HideActive;
    }

    FaceSetVisibilityChange::Toggle
}

pub fn changed_face_set_visibility(
    melyth: &mut MelythEngine,
    place: ViewOperatorPlace,
    variant: &OperatorChoice,
) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let mode = visibility_change_of(variant);
    let mut changed = false;

    melyth.with_session(place.view, |view, session| {
        changed = view.change_face_set_visibility_at(session, pixel, mode);
    });

    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_h_hides_the_active_face_set_and_h_toggles() {
        assert_eq!(
            visibility_change_of(&OperatorChoice::parse_choice("hide_active")),
            FaceSetVisibilityChange::HideActive
        );
        assert_eq!(visibility_change_of(&OperatorChoice::default()), FaceSetVisibilityChange::Toggle);
    }
}
