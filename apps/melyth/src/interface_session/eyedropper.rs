use super::*;
use melyth_hosting::interface_orchestrator::eyedropper_session::{
    begun_eyedropper, eyedropper_sample_at, finished_eyedropper,
};
use melyth_interface::screen::eyedropper_input::{EyedropperInput, eyedropper_input_of};

impl InterfaceSession {
    pub(super) fn started_eyedropper(&mut self, operation: &PressedOperation) -> bool {
        let PressedOperation::Operator { operator, choice } = operation else { return false };
        let Some(opened) = begun_eyedropper(&mut self.melyth, *operator, choice) else { return false };

        self.eyedropper = Some(opened);

        true
    }

    pub(super) fn responded_eyedropper(&mut self, event: &RegionEvent) -> bool {
        let Some(opened) = self.eyedropper.take() else { return false };

        match eyedropper_input_of(event, self.last_pointer_point) {
            EyedropperInput::Hold => self.eyedropper = Some(opened),
            EyedropperInput::Cancel => {
                opened.cancel();
            }
            EyedropperInput::Confirm(point) => {
                let sampled = eyedropper_sample_at(&self.entry.screen, opened.sampling(), point, self.pixels_per_point);

                if let Some(sample) = sampled
                    && finished_eyedropper(&mut self.melyth, opened, sample)
                {
                    self.refreshed_areas();
                }
            }
        }

        true
    }
}
