use melyth_action_values::operator_connection::operator_region::RegionShape;
use melyth_engine_session::bevel_hint_state::BevelHintState;
use melyth_engine_session::bevel_hints::BevelHints;
use melyth_engine_session::gesture_modal_hints::GestureModalHints;
use melyth_engine_session::knife_hint_state::KnifeHintState;
use melyth_engine_session::knife_modal_hints::KnifeModalHints;
use melyth_engine_session::loop_cut_hints::LoopCutHints;

use crate::window_bars::melyth_window_bars_snapshot::status_hint_of;
use crate::window_bars::status_bar_snapshot::StatusHint;

pub fn knife_status_bar_hints(state: &KnifeHintState) -> Vec<StatusHint> {
    KnifeModalHints::hints_for(state).iter().map(status_hint_of).collect()
}

pub fn bevel_status_bar_hints(state: &BevelHintState) -> Vec<StatusHint> {
    BevelHints::hints_for(state).iter().map(status_hint_of).collect()
}

pub fn region_gesture_status_bar_hints(shape: RegionShape) -> Vec<StatusHint> {
    let map = match shape {
        RegionShape::Box => "Gesture Box",
        RegionShape::Circle => "View3D Gesture Circle",
        RegionShape::Lasso => "Gesture Lasso",
        RegionShape::Line => "Gesture Straight Line",
    };

    GestureModalHints::hints_in(map).iter().map(status_hint_of).collect()
}

pub fn loop_cut_status_bar_hints() -> Vec<StatusHint> {
    LoopCutHints::hints().iter().map(status_hint_of).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_knife_state_reaches_the_hints_with_its_angle_mode_and_axis() {
        let state = KnifeHintState {
            snaps_midpoints: false,
            ignores_snapping: false,
            cut_through: true,
            axis: Some("X".to_owned()),
            shows_measurements: false,
            shows_hidden_cuts: false,
            angle_snapping: "screen".to_owned(),
            angle_degrees: 30.0,
            angle_increment_degrees: 15.0,
        };

        assert!(!knife_status_bar_hints(&state).is_empty());
        assert!(!loop_cut_status_bar_hints().is_empty());
        assert!(!region_gesture_status_bar_hints(RegionShape::Box).is_empty());
        assert!(!region_gesture_status_bar_hints(RegionShape::Circle).is_empty());
        assert!(!region_gesture_status_bar_hints(RegionShape::Lasso).is_empty());
        assert!(!region_gesture_status_bar_hints(RegionShape::Line).is_empty());
    }
}
