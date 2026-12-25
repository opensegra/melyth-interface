use std::path::PathBuf;

use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::imaging::geometry_surface_parameters::LoftParams;
use melyth_action_values::rigging::effort_shape::EffortShape;
use melyth_actions::actions_rigging::RiggingAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::pipeline::PipelineAction;
use melyth_actions::ui_tools::UiToolsAction;
use melyth_actions::workflow::WorkflowAction;
use melyth_screen_values::effort_dial::EffortDial;

pub const SURFACE_THRESHOLD_STEP_MM: f32 = 0.5;
pub const SURFACE_THRESHOLD_LOWEST_MM: f32 = 0.5;
pub const SURFACE_THRESHOLD_HIGHEST_MM: f32 = 10.0;
const LOFT_EXPONENT_STEP: f32 = 0.25;
const EFFORT_DIAL_STEP: f32 = 0.25;
const LOFT_EXPONENT_LOWEST: f32 = 1.0;
const LOFT_EXPONENT_HIGHEST: f32 = 10.0;

fn stepped_loft(loft: LoftParams, up: bool) -> LoftParams {
    let step = if up { LOFT_EXPONENT_STEP } else { -LOFT_EXPONENT_STEP };
    let exponent = (loft.exponent + step).clamp(LOFT_EXPONENT_LOWEST, LOFT_EXPONENT_HIGHEST);

    LoftParams { exponent, ..loft }
}

pub fn effort_step_action(action_name: &str, dial: EffortDial, up: bool) -> Action {
    let [weight, time, space, flow, horizontal, vertical, sagittal] =
        dial.dial_values(if up { EFFORT_DIAL_STEP } else { -EFFORT_DIAL_STEP });

    Action::Rigging(RiggingAction::ApplyEffortDials {
        action_name: action_name.to_owned(),
        weight,
        time,
        space,
        flow,
        shape: Some(EffortShape { horizontal, vertical, sagittal }),
    })
}

pub fn loft_step_action(part: PartId, loft: LoftParams, up: bool) -> Action {
    let command = Command::SetLoft { part, loft: stepped_loft(loft, up) };

    Action::Pipeline(PipelineAction::Execute { command: Box::new(command), gesture: None })
}

pub fn animation_check_action(fix_findings: bool) -> Action {
    Action::Workflow(WorkflowAction::RunAnimationCheck { part: None, auto_fix: Some(fix_findings) })
}

pub fn pattern_svg_row_action(path: PathBuf) -> Action {
    Action::UiTools(UiToolsAction::ExportSewingPatternSvg { part: None, path })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_moves_the_exponent_by_a_quarter_and_keeps_the_slices() {
        let loft = LoftParams { exponent: 2.5, slices: 40, segments: 24 };

        assert_eq!(stepped_loft(loft, true), LoftParams { exponent: 2.75, slices: 40, segments: 24 });
        assert_eq!(stepped_loft(loft, false), LoftParams { exponent: 2.25, slices: 40, segments: 24 });
    }

    #[test]
    fn the_exponent_stays_inside_the_slider_range() {
        let lowest = LoftParams { exponent: LOFT_EXPONENT_LOWEST, ..LoftParams::default() };
        let highest = LoftParams { exponent: LOFT_EXPONENT_HIGHEST, ..LoftParams::default() };

        assert_eq!(stepped_loft(lowest, false).exponent, LOFT_EXPONENT_LOWEST);
        assert_eq!(stepped_loft(highest, true).exponent, LOFT_EXPONENT_HIGHEST);
    }

    #[test]
    fn the_step_action_sets_the_part_loft_in_one_undoable_command() {
        let part = PartId(7);
        let loft = LoftParams::default();

        assert_eq!(
            loft_step_action(part, loft, true),
            Action::Pipeline(PipelineAction::Execute {
                command: Box::new(Command::SetLoft { part, loft: stepped_loft(loft, true) }),
                gesture: None,
            })
        );
    }

    #[test]
    fn the_panel_check_asks_for_the_fix_only_when_told_to() {
        let Action::Workflow(WorkflowAction::RunAnimationCheck { auto_fix, part }) = animation_check_action(true) else {
            panic!("not an animation check");
        };

        assert_eq!(auto_fix, Some(true));
        assert_eq!(part, None);
        assert!(matches!(
            animation_check_action(false),
            Action::Workflow(WorkflowAction::RunAnimationCheck { auto_fix: Some(false), .. })
        ));
    }

    #[test]
    fn a_rising_step_sets_only_the_vertical_shape_on_the_named_action() {
        let Action::Rigging(RiggingAction::ApplyEffortDials { action_name, weight, shape: Some(shape), .. }) =
            effort_step_action("Reach", EffortDial::Vertical, true)
        else {
            panic!("not the effort action");
        };

        assert_eq!((action_name.as_str(), weight), ("Reach", 0.0));
        assert_eq!(shape, EffortShape { horizontal: 0.0, vertical: EFFORT_DIAL_STEP, sagittal: 0.0 });
    }
}
