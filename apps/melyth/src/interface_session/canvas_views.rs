use super::*;
use melyth_actions::node_operations::node_add_menus::NodeAddMenus;
use melyth_interface::image_editor::armed_image_box::ArmedImageBox;
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_view_actions::ImageViewAction;
use melyth_interface::node_editor::node_view_navigation::NodeViewNavigation;
use melyth_interface::operations::node_editor_operator::NodeEditorOperator;
use melyth_interface::popup::menu_list_spec::MenuRow;
use melyth_interface::popup::popup_spec::PopupSpec;
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::screen::node_add_menus::{holds_node_menus, node_add_place_of, place_node_menus};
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

    pub(super) fn ran_node_region_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area))?;
        let region = &mut area.typed_region_mut::<AnimatedNodeEditor>()?.region;
        let reply = match operation {
            PressedOperation::NodeEditor(NodeEditorOperator::AddNew { node, location: None }) => {
                region.place_new_node(node.clone())
            }
            PressedOperation::Operator { .. } => region.perform_operator(&operation.control_id()),
            _ => return None,
        };

        if !reply.redraw && reply.commands.is_empty() {
            return None;
        }

        area.region_mut().forget_painting();

        let mut ran = true;

        for command in &reply.commands {
            if let Some(asked) = command.run_operation() {
                ran &= self.run_operator(asked);
            }
        }

        Some(ran)
    }

    pub(super) fn node_menus_of(&mut self, area: Option<i64>) -> Option<NodeAddMenus> {
        let area_id = area.or_else(|| operator_area_of_screen(&self.entry.screen))?;
        let workspace = self.shown_workspace()?;
        let kind = self.entry.screen.area_mut(area_id)?.typed_region::<AnimatedNodeEditor>()?.kind;
        let place = self.entry.hosts.node_place(&(workspace, area_id), kind).clone();
        let snapshot = self.melyth.engine.published_snapshot();

        snapshot.node_add_menus(node_add_place_of(&*snapshot, &place)?)
    }

    pub(super) fn placed_node_menus(&mut self, rows: &mut Vec<MenuRow>, area: Option<i64>) {
        if holds_node_menus(rows) {
            place_node_menus(rows, self.node_menus_of(area).as_ref());
        }
    }

    pub(super) fn listed_node_menus(&mut self, spec: &mut PopupSpec) {
        if let PopupContent::MenuList(list) = &mut spec.content {
            self.placed_node_menus(&mut list.rows, None);
        }
    }
}
