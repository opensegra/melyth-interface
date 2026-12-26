use super::*;
use melyth_action_values::mask::data_block::MaskFrameView;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::mask::mask_action::MaskAction;
use melyth_actions::operator_ids::Action;
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::mask_overlay::mask_slide::MaskSlide;
use melyth_interface::region::canvas_answer::CanvasAnswer;
use melyth_interface::screen::melyth_screen_operator::{OperatorEventOutcome, operator_area_of_screen};
use melyth_interface::screen::part_regions::media_part::MediaPartRegion;

const FRAME_TOLERANCE: f32 = 1e-4;

fn matches_frame(held: &MaskFrameView, shown: &MaskFrameView) -> bool {
    let nearly = |first: f32, second: f32| (first - second).abs() <= FRAME_TOLERANCE * second.abs();

    held.frame_size == shown.frame_size
        && nearly(held.pixel_aspect, shown.pixel_aspect)
        && nearly(held.zoom[0], shown.zoom[0])
        && nearly(held.zoom[1], shown.zoom[1])
}

impl InterfaceSession {
    fn operated_image(&mut self) -> Option<&mut ImageEditorRegion> {
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;

        area.typed_region_mut::<ImageEditorRegion>()
    }

    pub(super) fn mask_canvas_holds_keys(&mut self) -> bool {
        self.operated_image().is_some_and(|image| image.holds_mask_keys())
    }

    pub(super) fn matched_mask_frame(&mut self) {
        let in_clip = self.operated_media().and_then(|media| media.region.mask_frame_view());
        let Some(shown) = in_clip.or_else(|| self.operated_image().and_then(|image| image.mask_frame_view())) else {
            return;
        };

        let held = self.melyth.engine.published_snapshot().clip_editor().mask_frame;
        if held.is_some_and(|held| matches_frame(&held, &shown)) {
            return;
        }

        self.applied_setter_action(Action::Mask(MaskAction::FrameViewSet {
            frame_size: Some(shown.frame_size),
            pixel_aspect: Some(shown.pixel_aspect),
            zoom: Some(shown.zoom),
        }));
    }

    pub(super) fn mask_canvas_outcome(&mut self, operation: &PressedOperation) -> Option<OperatorEventOutcome> {
        let answer = self.operated_image()?.answer_mask_operator(operation)?;

        Some(self.answered_canvas(answer))
    }

    pub(super) fn answered_canvas(&mut self, answer: CanvasAnswer) -> OperatorEventOutcome {
        if let Some(area) =
            operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))
        {
            area.region_mut().forget_painting();
        }

        match answer {
            CanvasAnswer::PassedOn => OperatorEventOutcome::PassedThrough,
            CanvasAnswer::Taken => OperatorEventOutcome::Finished,
            CanvasAnswer::Applied { actions, passes_on } => {
                for action in actions {
                    self.applied_setter_action(action);
                }

                self.refreshed_areas();

                if passes_on { OperatorEventOutcome::PassedThrough } else { OperatorEventOutcome::Finished }
            }
            CanvasAnswer::Tried { slide } => self.tried_mask_slide(slide),
        }
    }

    fn tried_mask_slide(&mut self, slide: MaskSlide) -> OperatorEventOutcome {
        let gesture = slide.gesture;

        self.applied_setter_action(Action::Interface(InterfaceAction::BeginGesture { gesture }));

        if !self.finished_setter_action(Action::Mask(slide.first_action())) {
            self.applied_setter_action(Action::Interface(InterfaceAction::EndGesture { gesture, cancel: true }));

            return OperatorEventOutcome::PassedThrough;
        }

        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area));

        if let Some(area) = area {
            if let Some(media) = area.typed_region_mut::<MediaPartRegion>() {
                media.region.hold_mask_slide(slide);
            } else if let Some(image) = area.typed_region_mut::<ImageEditorRegion>() {
                image.hold_mask_slide(slide);
            }
        }

        self.refreshed_areas();

        OperatorEventOutcome::Finished
    }
}
