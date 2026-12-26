use melyth_action_values::animation_core_values::keying_targets::SequencerTimeChange;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::operator_ids::Action;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::region::text_editor_rows::whole_number_of;
use crate::timeline::melyth_timeline_snapshot::frame_jump_of;
use crate::timeline::timeline_operators::{FRAME_CURRENT_PATH, TimelineOperation};

fn time_action(change: SequencerTimeChange) -> Action {
    Action::Animation(AnimationAction::MoveSequencerTime { change })
}

pub fn sequencer_frame_action(path: &str, shown: &ShownValue) -> Option<Action> {
    if path != FRAME_CURRENT_PATH {
        return None;
    }

    whole_number_of(shown).map(|frame| time_action(SequencerTimeChange::Frame { frame: frame as f32 }))
}

pub fn sequencer_jump_action(operation: TimelineOperation) -> Option<Action> {
    frame_jump_of(operation).map(|jump| time_action(SequencerTimeChange::Jump { jump }))
}

#[cfg(test)]
mod tests {
    use melyth_action_values::animation_core_values::keying_targets::FrameJump;

    use super::*;

    #[test]
    fn only_the_current_frame_and_the_jumps_move_the_sequencers_time() {
        let frame = ShownValue::Whole(12);

        assert_eq!(
            sequencer_frame_action(FRAME_CURRENT_PATH, &frame),
            Some(time_action(SequencerTimeChange::Frame { frame: 12.0 }))
        );
        assert_eq!(sequencer_frame_action("scene.frame_start", &frame), None);
        assert_eq!(
            sequencer_jump_action(TimelineOperation::JumpToEnd),
            Some(time_action(SequencerTimeChange::Jump { jump: FrameJump::End }))
        );
        assert_eq!(sequencer_jump_action(TimelineOperation::ToggleAutoKeying), None);
    }
}
