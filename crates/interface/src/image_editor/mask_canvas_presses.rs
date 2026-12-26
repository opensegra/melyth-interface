use melyth_action_values::mask::data_block::MaskFrameView;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::operator_ids::Action;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::LogicalPointerButton;
use crate::image_editor::canvas_gestures::CanvasGesture;
use crate::image_editor::engine_request::ImageEditorCommand;
use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::image_editor::mask_editor_tools::MaskEditorTool;
use crate::image_editor::mask_gestures::{
    MASK_CIRCLE_RADIUS_PIXELS, MaskDrag, MaskGesture, WaitingMaskPick, mask_at, press_waiting_pick, start_modal,
};
use crate::mask_overlay::mask_canvas_picks::{MASK_EDITING_KEYMAPS, mask_frame_view, mask_lasso_mode, mask_pick_at};
use crate::mask_overlay::mask_slide::{MaskSlide, MaskSlideKind};
use crate::mask_overlay::mask_transform_modal::MaskModalKind;
use crate::region::canvas_answer::CanvasAnswer;

const RADIUS_STEP_PIXELS: f32 = 3.0;
const SMALLEST_RADIUS_PIXELS: f32 = 2.0;

const fn is_mask_transform(operator: OperatorId) -> bool {
    matches!(
        operator,
        OperatorId::TRANSFORM_TRANSLATE
            | OperatorId::TRANSFORM_ROTATE
            | OperatorId::TRANSFORM_RESIZE
            | OperatorId::TRANSFORM_TRANSFORM
    )
}

impl ImageEditorRegion {
    pub fn mask_frame_view(&self) -> Option<MaskFrameView> {
        self.edits_masks().then(|| mask_frame_view(&self.view_transform()))
    }

    pub fn mask_pointer_keymaps(&self) -> Option<&'static [&'static str]> {
        self.edits_masks().then_some(&MASK_EDITING_KEYMAPS)
    }

    pub fn leaves_press_at(&self, point: RegionPoint) -> bool {
        self.mask_press.is_some() && self.geometry().canvas.contains(point)
    }

    pub fn follows_mask_drag(&self) -> bool {
        matches!(&self.gesture, Some(CanvasGesture::Mask(MaskGesture::Drag { follows_pointer: true, .. })))
    }

    pub fn waiting_mask_pick(&self) -> Option<WaitingMaskPick> {
        match &self.gesture {
            Some(CanvasGesture::Mask(MaskGesture::Waiting(waiting))) => Some(*waiting),
            _ => None,
        }
    }

    pub fn holds_mask_keys(&self) -> bool {
        self.waiting_mask_pick().is_some()
            || matches!(
                &self.gesture,
                Some(CanvasGesture::Mask(MaskGesture::Drag { .. } | MaskGesture::Circle { stays: true, .. }))
            )
    }

    pub fn leave_mask_press(&mut self, point: RegionPoint) {
        let tool_takes_press = match self.settings.mask_tool {
            MaskEditorTool::SelectCircle | MaskEditorTool::Cursor => true,
            MaskEditorTool::Tweak => self.modifiers.shift && !self.modifiers.command && !self.modifiers.control,
            tool => tool.annotate_mode().is_some(),
        };
        let tool_gesture = matches!(&self.gesture, None | Some(CanvasGesture::Mask(_)));

        self.mask_press = (self.edits_masks() && tool_gesture && !tool_takes_press).then_some(point);
    }

    pub fn press_waiting_mask(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
    ) -> Option<Vec<ImageEditorCommand>> {
        let waiting = self.waiting_mask_pick()?;

        self.forget_layout();

        match button {
            LogicalPointerButton::Primary if self.geometry().canvas.contains(point) => {
                let (gesture, commands) = press_waiting_pick(&self.gesture_context(), waiting, point);

                self.gesture = gesture.map(CanvasGesture::Mask);

                Some(commands)
            }
            LogicalPointerButton::Secondary => {
                self.gesture = None;

                Some(Vec::new())
            }
            _ => Some(Vec::new()),
        }
    }

    pub fn wait_for_next_circle(&mut self, released: &CanvasGesture) {
        if let CanvasGesture::Mask(MaskGesture::Circle { radius_pixels, stays: true, .. }) = released {
            let waiting = WaitingMaskPick::Circle { radius_pixels: *radius_pixels };

            self.gesture = Some(CanvasGesture::Mask(MaskGesture::Waiting(waiting)));
        }
    }

    pub fn scroll_mask_circle(&mut self, scrolled_points: f32) -> bool {
        let radius_pixels = match &mut self.gesture {
            Some(CanvasGesture::Mask(
                MaskGesture::Waiting(WaitingMaskPick::Circle { radius_pixels })
                | MaskGesture::Circle { radius_pixels, .. },
            )) => radius_pixels,
            _ => return false,
        };
        let step = if scrolled_points > 0.0 { RADIUS_STEP_PIXELS } else { -RADIUS_STEP_PIXELS };

        *radius_pixels = (*radius_pixels + step).max(SMALLEST_RADIUS_PIXELS);
        self.forget_layout();

        true
    }

    pub fn mask_circle_points(&self) -> Option<f32> {
        match &self.gesture {
            Some(CanvasGesture::Mask(
                MaskGesture::Waiting(WaitingMaskPick::Circle { radius_pixels })
                | MaskGesture::Circle { radius_pixels, .. },
            )) => Some(radius_pixels * reference_scale_roots().ui_scale_factor),
            _ => None,
        }
    }

    pub fn mask_box_corners(&self) -> Option<(RegionPoint, RegionPoint)> {
        match &self.gesture {
            Some(CanvasGesture::Mask(MaskGesture::BoxPick { start, moved: true, .. })) => {
                Some((*start, self.pointer.unwrap_or(*start)))
            }
            _ => None,
        }
    }

    fn mask_pointer(&self) -> Option<RegionPoint> {
        self.mask_press.or(self.pointer).filter(|point| self.geometry().canvas.contains(*point))
    }

    fn wait_for_mask_pick(&mut self, waiting: WaitingMaskPick) -> CanvasAnswer {
        self.gesture = Some(CanvasGesture::Mask(MaskGesture::Waiting(waiting)));
        self.forget_layout();

        CanvasAnswer::Taken
    }

    fn start_mask_transform(&mut self, operation: &PressedOperation, point: RegionPoint) -> Option<CanvasAnswer> {
        if self.gesture.is_some() {
            return Some(CanvasAnswer::Taken);
        }

        let kind = MaskModalKind::of_operation(operation)?;
        let has_selection = self.snapshot.mask.canvas.selection_median.is_some();
        if !has_selection {
            return Some(CanvasAnswer::PassedOn);
        }

        let (modal, commands) = start_modal(&mut self.gesture_context(), point, kind);
        let actions = commands.iter().filter_map(|command| command.action().cloned()).collect();
        let follows_pointer = self.mask_press.is_none();

        self.gesture =
            Some(CanvasGesture::Mask(MaskGesture::Drag { drag: MaskDrag::Transform(modal), follows_pointer }));

        Some(CanvasAnswer::Applied { actions, passes_on: false })
    }

    pub fn hold_mask_slide(&mut self, slide: MaskSlide) {
        let follows_pointer = self.mask_press.is_none();

        self.gesture = Some(CanvasGesture::Mask(MaskGesture::Drag { drag: MaskDrag::Slide(slide), follows_pointer }));
        self.forget_layout();
    }

    pub fn answer_mask_operator(&mut self, operation: &PressedOperation) -> Option<CanvasAnswer> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };
        if !self.edits_masks() {
            return None;
        }
        if self.holds_mask_keys() {
            return Some(CanvasAnswer::Taken);
        }

        match *operator {
            OperatorId::MASK_SELECT_BOX => return Some(self.wait_for_mask_pick(WaitingMaskPick::Box)),
            OperatorId::MASK_SELECT_CIRCLE => {
                let waiting = WaitingMaskPick::Circle { radius_pixels: MASK_CIRCLE_RADIUS_PIXELS };

                return Some(self.wait_for_mask_pick(waiting));
            }
            OperatorId::MASK_SELECT_LASSO => {
                let mode = mask_lasso_mode(choice);
                let Some(point) = self.mask_press else {
                    return Some(self.wait_for_mask_pick(WaitingMaskPick::Lasso { mode }));
                };

                self.gesture = Some(CanvasGesture::Mask(MaskGesture::Lasso { points: vec![point], mode }));
                self.forget_layout();

                return Some(CanvasAnswer::Taken);
            }
            _ => {}
        }

        let point = self.mask_pointer()?;

        if *operator == OperatorId::UV_CURSOR_SET {
            self.settings.uv_cursor = self.view_transform().uv_at(point);
            self.gesture = self.mask_press.map(|_| CanvasGesture::Mask(MaskGesture::Cursor));
            self.forget_layout();

            return Some(CanvasAnswer::Taken);
        }
        if *operator == OperatorId::TRANSFORM_TRANSLATE && choice.names(ChoiceWord::CursorTransform) {
            return Some(CanvasAnswer::Taken);
        }
        if is_mask_transform(*operator) {
            return self.start_mask_transform(operation, point);
        }

        let location = mask_at(&self.view_transform(), point);

        if let Some(kind) = MaskSlideKind::of_operator(*operator) {
            let gesture = self.gesture_context().next_gesture();

            return Some(CanvasAnswer::Tried { slide: MaskSlide::starting(kind, gesture, location) });
        }

        let picked = mask_pick_at(*operator, choice, location)?;

        Some(CanvasAnswer::Applied {
            actions: vec![Action::Mask(picked)],
            passes_on: *operator == OperatorId::MASK_SELECT,
        })
    }
}
