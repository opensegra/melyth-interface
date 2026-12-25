use melyth_screen_values::l16_ui_tools::{L16ViewportTool, L16ViewportToolsViewState, PoseFrameJointView, TwoSunsWarningView};

pub fn select_l16_viewport_tool(state: &mut L16ViewportToolsViewState, tool: L16ViewportTool) {
    state.active_tool = tool;
}

pub fn place_pose_frame_joint(state: &mut L16ViewportToolsViewState, joint: usize, position_px: [f32; 2]) {
    state.active_tool = L16ViewportTool::DrawFramePose;

    match state.pose_frame_joints.iter_mut().find(|placed| placed.joint == joint) {
        Some(placed) => placed.position_px = position_px,
        None => state.pose_frame_joints.push(PoseFrameJointView { joint, position_px, depth_sign: 1.0, flipped: false }),
    }
}

pub fn pose_frame_joint_under(state: &L16ViewportToolsViewState, point_px: [f32; 2], radius_px: f32) -> Option<usize> {
    state
        .pose_frame_joints
        .iter()
        .map(|placed| {
            let (dx, dy) = (placed.position_px[0] - point_px[0], placed.position_px[1] - point_px[1]);

            (placed.joint, dx * dx + dy * dy)
        })
        .filter(|(_, distance_squared)| *distance_squared <= radius_px * radius_px)
        .min_by(|first, second| first.1.total_cmp(&second.1))
        .map(|(joint, _)| joint)
}

pub fn drawn_pose_frame_points(state: &L16ViewportToolsViewState) -> Vec<[f32; 2]> {
    let mut placed: Vec<&PoseFrameJointView> = state.pose_frame_joints.iter().collect();

    placed.sort_by_key(|joint| joint.joint);

    placed.iter().map(|joint| joint.position_px).collect()
}

pub fn show_solved_pose_frame(state: &mut L16ViewportToolsViewState, depth_signs: &[f32], flipped_joints: &[usize]) {
    for placed in &mut state.pose_frame_joints {
        placed.depth_sign = depth_signs.get(placed.joint).copied().unwrap_or(1.0);
        placed.flipped = flipped_joints.contains(&placed.joint);
    }
}

pub fn show_two_suns_warning(state: &mut L16ViewportToolsViewState, found: Option<(usize, usize, f32)>) {
    state.two_suns_warning =
        found.map(|(first, second, angle_radians)| TwoSunsWarningView { first, second, angle_deg: angle_radians.to_degrees() });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_suns_warning_shows_in_degrees_and_clears() {
        let mut state = L16ViewportToolsViewState::default();

        show_two_suns_warning(&mut state, Some((0, 1, std::f32::consts::FRAC_PI_2)));

        assert!((state.two_suns_warning.as_ref().map_or(0.0, |warning| warning.angle_deg) - 90.0).abs() < 1e-3);

        show_two_suns_warning(&mut state, None);

        assert!(state.two_suns_warning.is_none());
    }

    #[test]
    fn placing_a_joint_twice_moves_it_and_the_points_come_back_in_joint_order() {
        let mut state = L16ViewportToolsViewState::default();

        place_pose_frame_joint(&mut state, 1, [10.0, 0.0]);
        place_pose_frame_joint(&mut state, 0, [0.0, 0.0]);
        place_pose_frame_joint(&mut state, 1, [12.0, 5.0]);

        assert_eq!(drawn_pose_frame_points(&state), vec![[0.0, 0.0], [12.0, 5.0]]);
        assert_eq!(state.active_tool, L16ViewportTool::DrawFramePose);
    }

    #[test]
    fn the_nearest_joint_inside_the_radius_is_the_one_to_flip() {
        let mut state = L16ViewportToolsViewState::default();

        place_pose_frame_joint(&mut state, 0, [0.0, 0.0]);
        place_pose_frame_joint(&mut state, 1, [6.0, 0.0]);

        assert_eq!(pose_frame_joint_under(&state, [5.0, 0.0], 8.0), Some(1));
        assert_eq!(pose_frame_joint_under(&state, [50.0, 0.0], 8.0), None);
    }

    #[test]
    fn a_solved_pose_marks_each_joint_with_its_depth_side_and_flip() {
        let mut state = L16ViewportToolsViewState::default();

        place_pose_frame_joint(&mut state, 0, [0.0, 0.0]);
        place_pose_frame_joint(&mut state, 1, [6.0, 0.0]);
        show_solved_pose_frame(&mut state, &[1.0, -1.0], &[1]);

        assert_eq!((state.pose_frame_joints[1].depth_sign, state.pose_frame_joints[1].flipped), (-1.0, true));
        assert!(!state.pose_frame_joints[0].flipped);
    }
}
