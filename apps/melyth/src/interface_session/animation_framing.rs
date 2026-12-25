use super::*;
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::view_framing::ViewFraming;
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;

impl InterfaceSession {
    pub(super) fn ran_animation_framing(&mut self, operation: &PressedOperation) -> Option<bool> {
        let framing = ViewFraming::of_operator(operation.operator()?)?;
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let framed = area.typed_region_mut::<AnimationEditorsRegion>()?.frame_view(framing);

        if framed {
            area.region_mut().forget_painting();
        }

        Some(framed)
    }
}
