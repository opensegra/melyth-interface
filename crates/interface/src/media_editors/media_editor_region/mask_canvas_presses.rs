use melyth_action_values::mask::data_block::MaskFrameView;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::actions_clip::clip_action_choices::ClipSelectMode;
use melyth_actions::mask::mask_action::MaskSelectMode;
use melyth_actions::operator_ids::Action;

use crate::mask_overlay::mask_canvas_picks::{mask_frame_view, mask_lasso_mode, mask_pick_at};
use crate::mask_overlay::mask_slide::{MaskSlide, MaskSlideKind};
use crate::region::canvas_answer::CanvasAnswer;

use super::MediaEditorRegion;

pub(super) const fn mask_mode_of(mode: ClipSelectMode) -> MaskSelectMode {
    match mode {
        ClipSelectMode::Set => MaskSelectMode::Set,
        ClipSelectMode::Add => MaskSelectMode::Add,
        ClipSelectMode::Sub => MaskSelectMode::Sub,
    }
}

const fn clip_mode_of(mode: MaskSelectMode) -> ClipSelectMode {
    match mode {
        MaskSelectMode::Set => ClipSelectMode::Set,
        MaskSelectMode::Add => ClipSelectMode::Add,
        MaskSelectMode::Sub => ClipSelectMode::Sub,
    }
}

const fn needs_tracking_mode(operator: OperatorId) -> bool {
    matches!(
        operator,
        OperatorId::CLIP_SLIDE_MARKER
            | OperatorId::CLIP_SLIDE_PLANE_MARKER
            | OperatorId::CLIP_ADD_MARKER_SLIDE
            | OperatorId::CLIP_ADD_MARKER_MOVE
            | OperatorId::CLIP_ADD_MARKER_AT_CLICK
            | OperatorId::CLIP_SELECT_BOX
            | OperatorId::CLIP_SELECT_CIRCLE
            | OperatorId::CLIP_SELECT_LASSO
    )
}

impl MediaEditorRegion {
    pub fn mask_frame_view(&self) -> Option<MaskFrameView> {
        self.masked_clip()?;

        self.clip_view_transform().map(|view| mask_frame_view(&view))
    }

    pub(super) fn answer_mask_operator(
        &mut self,
        operator: OperatorId,
        choice: &OperatorChoice,
    ) -> Option<CanvasAnswer> {
        self.masked_clip()?;

        let moves_cursor = operator == OperatorId::TRANSFORM_TRANSLATE && choice.names(ChoiceWord::CursorTransform);
        if needs_tracking_mode(operator) || operator == OperatorId::UV_CURSOR_SET || moves_cursor {
            return Some(CanvasAnswer::PassedOn);
        }

        match operator {
            OperatorId::MASK_SELECT_BOX => return Some(self.picked(self.waiting_box())),
            OperatorId::MASK_SELECT_CIRCLE => return Some(self.picked(self.waiting_circle())),
            OperatorId::MASK_SELECT_LASSO => {
                return Some(self.picked(self.lasso_from_press(clip_mode_of(mask_lasso_mode(choice)))));
            }
            _ => {}
        }

        let location = self.mask_position_at(self.canvas_pointer()?)?;

        if let Some(kind) = MaskSlideKind::of_operator(operator) {
            let slide = MaskSlide::starting(kind, self.next_canvas_gesture(), location);

            return Some(CanvasAnswer::Tried { slide });
        }

        let picked = mask_pick_at(operator, choice, location)?;

        Some(CanvasAnswer::Applied {
            actions: vec![Action::Mask(picked)],
            passes_on: operator == OperatorId::MASK_SELECT,
        })
    }
}
