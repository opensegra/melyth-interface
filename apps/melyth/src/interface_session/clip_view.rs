use super::*;
use melyth_interface::mask_overlay::mask_transform_modal::MaskModalKind;
use melyth_interface::media_editors::clip_view_navigation::ClipViewNavigation;
use melyth_interface::region::annotation_canvas::annotate_mode_of;
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::screen::part_regions::media_part::MediaPartRegion;

impl InterfaceSession {
    pub(super) fn ran_canvas_annotation(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator: OperatorId::GPENCIL_ANNOTATE, choice } = operation else {
            return None;
        };

        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let media = area.typed_region_mut::<MediaPartRegion>()?;

        Some(media.region.arm_annotation(annotate_mode_of(choice)))
    }

    pub(super) fn ran_clip_mask_transform(&mut self, operation: &PressedOperation) -> Option<bool> {
        let kind = MaskModalKind::of_operation(operation)?;
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;

        area.typed_region_mut::<MediaPartRegion>()?.region.start_mask_transform(kind)
    }

    pub(super) fn ran_clip_view(&mut self, operation: &PressedOperation) -> Option<bool> {
        let navigation = ClipViewNavigation::of_operation(operation)?;
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let navigated = area.typed_region_mut::<MediaPartRegion>()?.region.navigate_clip_view(navigation);

        if navigated {
            area.region_mut().forget_painting();
        }

        Some(navigated)
    }
}
