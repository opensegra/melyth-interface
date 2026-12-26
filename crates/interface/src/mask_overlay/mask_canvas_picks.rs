use melyth_action_values::mask::data_block::MaskFrameView;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::mask::mask_action::{MaskAction, MaskSelectMode};
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;

use crate::image_editor::image_view_transform::ImageViewTransform;

pub const MASK_EDITING_KEYMAPS: [&str; 1] = ["Mask Editing"];

pub fn mask_pick_at(operator: OperatorId, choice: &OperatorChoice, location: [f32; 2]) -> Option<MaskAction> {
    match operator {
        OperatorId::MASK_SELECT => Some(MaskAction::Select {
            location: Some(location),
            extend: Some(choice.names(ChoiceWord::Extend)),
            deselect: Some(choice.names(ChoiceWord::Deselect)),
            toggle: Some(choice.names(ChoiceWord::Toggle)),
            deselect_all: Some(choice.names(ChoiceWord::DeselectAll)),
            select_passthrough: Some(choice.names(ChoiceWord::SelectPassthrough)),
        }),
        OperatorId::MASK_SELECT_LINKED_PICK => Some(MaskAction::SelectLinkedPick {
            location: Some(location),
            deselect: Some(choice.names(ChoiceWord::Deselect)),
        }),
        _ => None,
    }
}

pub fn mask_lasso_mode(choice: &OperatorChoice) -> MaskSelectMode {
    if choice.names(ChoiceWord::Add) {
        MaskSelectMode::Add
    } else if choice.names(ChoiceWord::Sub) {
        MaskSelectMode::Sub
    } else {
        MaskSelectMode::Set
    }
}

pub fn mask_frame_view(view: &ImageViewTransform) -> MaskFrameView {
    let shown = view.image_rect();
    let frame_size = [view.image_width_pixels.max(1.0) as f32, view.image_height_pixels.max(1.0) as f32];
    let points_per_unit = reference_scale_roots().ui_scale_factor;

    MaskFrameView {
        frame_size,
        pixel_aspect: (view.aspect[1] / view.aspect[0]) as f32,
        zoom: [shown.width / frame_size[0] / points_per_unit, shown.height / frame_size[1] / points_per_unit],
    }
}
