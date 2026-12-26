use melyth_actions::operator_ids::Action;

use crate::mask_overlay::mask_slide::MaskSlide;

#[derive(Clone, Debug, PartialEq)]
pub enum CanvasAnswer {
    PassedOn,
    Taken,
    Applied { actions: Vec<Action>, passes_on: bool },
    Tried { slide: MaskSlide },
}
