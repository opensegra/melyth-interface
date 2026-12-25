use super::*;
use melyth_interface::media_editors::clip_view_navigation::ClipViewNavigation;
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;

impl InterfaceSession {
    pub(super) fn ran_clip_view(&mut self, operation: &PressedOperation) -> Option<bool> {
        let navigation = ClipViewNavigation::of_operation(operation)?;
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let navigated = area.typed_region_mut::<MediaEditorRegion>()?.navigate_clip_view(navigation);

        if navigated {
            area.region_mut().forget_painting();
        }

        Some(navigated)
    }
}
