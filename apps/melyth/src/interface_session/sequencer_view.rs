use super::*;
use melyth_interface::media_editors::sequencer_preview_view::{PreviewBorderPurpose, SequencerViewNavigation};
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::screen::part_regions::media_part::MediaPartRegion;

impl InterfaceSession {
    pub(super) fn ran_preview_border(&mut self, operation: &PressedOperation) -> Option<bool> {
        let purpose = match operation.operator()? {
            OperatorId::SEQUENCER_VIEW_GHOST_BORDER => PreviewBorderPurpose::Ghost,
            OperatorId::VIEW2D_ZOOM_BORDER => PreviewBorderPurpose::Zoom,
            _ => return None,
        };

        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let started = area.typed_region_mut::<MediaPartRegion>()?.region.start_preview_border(purpose);

        if started {
            area.region_mut().forget_painting();
        }

        Some(started)
    }

    pub(super) fn ran_sequencer_view(&mut self, operation: &PressedOperation) -> Option<bool> {
        let navigation = SequencerViewNavigation::of_operation(operation)?;
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let navigated = area.typed_region_mut::<MediaPartRegion>()?.region.navigate_view(navigation);

        if navigated {
            area.region_mut().forget_painting();
        }

        Some(navigated)
    }
}
