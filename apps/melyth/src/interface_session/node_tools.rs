use super::*;
use melyth_action_values::node_editor::node_tools::NodeToolView;
use melyth_actions::actions_nodes::nodes_actions::NodeAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::view_projection::ViewProjection;
use melyth_interface::operations::node_tool_run::NodeToolRun;

fn tool_view_of(projection: &ViewProjection, pixel: Vec2) -> NodeToolView {
    let ViewProjection { camera, width_pixels, height_pixels } = projection;
    let aspect = width_pixels / height_pixels.max(1.0);

    NodeToolView {
        mouse_position: [pixel.x.round() as i32, (height_pixels - pixel.y).round() as i32],
        region_size: [width_pixels.round() as i32, height_pixels.round() as i32],
        viewport_projection_matrix: camera.projection(aspect).to_cols_array(),
        viewport_view_matrix: camera.view_matrix().to_cols_array(),
        viewport_is_perspective: !camera.orthographic,
    }
}

impl InterfaceSession {
    pub(super) fn ran_node_tool(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::NodeTool(tool) = operation else { return None };

        if tool.waits_for_click {
            self.waiting_region_operation = Some(operation.clone());

            return Some(true);
        }

        Some(self.ran_node_tool_at(tool, self.last_pointer_point))
    }

    pub(super) fn ran_node_tool_at(&mut self, tool: &NodeToolRun, point: Option<RegionPoint>) -> bool {
        let areas = self.entry.screen.shown_areas();
        let under_pointer = areas
            .iter()
            .filter(|area| point.is_some_and(|point| area.content.contains(point)))
            .find_map(|area| area.bound_view);
        let Some(view) = under_pointer.or_else(|| areas.iter().find_map(|area| area.bound_view)) else {
            return false;
        };

        let pixel = point.and_then(|point| self.gizmo_pixel_of(view, point)).unwrap_or_default();
        let mut projection = None;

        self.melyth.with_session(view, |shown, _| projection = Some(shown.view_projection()));

        let Some(projection) = projection else { return false };

        self.applied_setter_action(Action::Node(NodeAction::ExecuteNodeGroup {
            tree: tool.tree,
            inputs: Vec::new(),
            view: tool_view_of(&projection, pixel),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_actions::render_gpu_core::camera::orbit_camera_startup::OrbitCamera;

    #[test]
    fn a_node_tool_reads_the_pointer_from_the_bottom_left_of_the_view() {
        let projection = ViewProjection { camera: OrbitCamera::startup(), width_pixels: 800.0, height_pixels: 600.0 };
        let view = tool_view_of(&projection, Vec2::new(200.0, 100.0));

        assert_eq!((view.mouse_position, view.region_size), ([200, 500], [800, 600]));
        assert!(view.viewport_is_perspective);
    }
}
