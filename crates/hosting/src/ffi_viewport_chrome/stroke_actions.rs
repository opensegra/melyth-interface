use melyth_actions::operator_ids::Action;
use melyth_actions::ui_tools::UiToolsAction;

pub fn doodle_preview_row_action(stroke_px: &[[f32; 2]], draw_duration_s: f32) -> Option<Action> {
    (stroke_px.len() >= 2).then(|| {
        Action::UiTools(UiToolsAction::PreviewMotionDoodle { stroke_px: stroke_px.to_vec(), draw_duration_s: Some(draw_duration_s) })
    })
}

pub fn doodle_apply_row_action(stroke_px: &[[f32; 2]], draw_duration_s: f32) -> Option<Action> {
    (stroke_px.len() >= 2).then(|| {
        Action::UiTools(UiToolsAction::ApplyMotionDoodle { part: None, stroke_px: stroke_px.to_vec(), draw_duration_s: Some(draw_duration_s) })
    })
}

pub fn plush_row_action(outline_metres: Vec<[f32; 2]>) -> Option<Action> {
    (outline_metres.len() >= 3).then_some(Action::UiTools(UiToolsAction::BuildPlushFromSketch { outline_2d: outline_metres, inflation_m: None }))
}

pub fn line_of_action_row_action(stroke_pixels: &[[f32; 2]]) -> Option<Action> {
    (stroke_pixels.len() >= 2).then(|| {
        Action::UiTools(UiToolsAction::PoseByLineOfAction { part: None, stroke_2d: stroke_pixels.to_vec(), bone_count: None })
    })
}

pub fn puppet_spot_row_action(stroke_pixels: &[[f32; 2]]) -> Option<Action> {
    stroke_pixels.last().map(|point| Action::UiTools(UiToolsAction::PlacePuppetSpot { part: None, spot_xy: *point }))
}

pub fn puppet_performance_row_action(stroke_pixels: &[[f32; 2]], stroke_seconds: f32) -> Option<Action> {
    (stroke_pixels.len() >= 2).then(|| {
        Action::UiTools(UiToolsAction::RecordPuppetPerformance {
            part: None,
            pointer_path: stroke_pixels.to_vec(),
            duration_s: stroke_seconds,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stroke_too_short_to_follow_gives_no_action() {
        let point = [[4.0, 2.0]];

        assert_eq!(doodle_preview_row_action(&point, 1.0), None);
        assert_eq!(doodle_apply_row_action(&point, 1.0), None);
        assert_eq!(line_of_action_row_action(&point), None);
        assert_eq!(puppet_performance_row_action(&point, 1.0), None);
        assert_eq!(plush_row_action(vec![[0.0, 0.0], [1.0, 0.0]]), None);
        assert_eq!(puppet_spot_row_action(&[]), None);
    }

    #[test]
    fn a_puppet_spot_is_placed_where_the_stroke_ends() {
        assert_eq!(
            puppet_spot_row_action(&[[0.0, 0.0], [5.0, 6.0]]),
            Some(Action::UiTools(UiToolsAction::PlacePuppetSpot { part: None, spot_xy: [5.0, 6.0] }))
        );
    }
}
