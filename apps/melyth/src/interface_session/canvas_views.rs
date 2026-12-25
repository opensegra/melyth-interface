use super::*;
use melyth_interface::image_editor::armed_image_box::ArmedImageBox;
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_view_actions::ImageViewAction;
use melyth_interface::node_editor::node_view_navigation::NodeViewNavigation;
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::screen::part_regions::node_editor_part::AnimatedNodeEditor;

impl InterfaceSession {
    pub(super) fn ran_image_view(&mut self, operation: &PressedOperation) -> Option<bool> {
        let action = ImageViewAction::of_operation(operation);
        let armed = operation.operator().and_then(ArmedImageBox::of_operator);

        if action.is_none() && armed.is_none() {
            return None;
        }

        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let region = area.typed_region_mut::<ImageEditorRegion>()?;
        let navigated = match action {
            Some(action) => region.navigate_view(action),
            None => armed.is_some_and(|armed| region.arm_box(armed)),
        };

        if navigated {
            area.region_mut().forget_painting();
        }

        Some(navigated)
    }

    pub(super) fn ran_node_view(&mut self, operation: &PressedOperation) -> Option<bool> {
        let navigation = NodeViewNavigation::of_operation(operation)?;
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let Some(reply) = area.typed_region_mut::<AnimatedNodeEditor>()?.region.navigate_node_view(navigation) else {
            return Some(false);
        };

        area.region_mut().forget_painting();

        let mut ran = true;

        for command in &reply.commands {
            if let Some(asked) = command.run_operation() {
                ran &= self.run_operator(asked);
            }
        }

        Some(ran)
    }
}
