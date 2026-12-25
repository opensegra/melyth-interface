use melyth_screen_values::l16_ui_tools::{CutAwayAxis, L16ViewportToolsViewState};

use crate::hit_path::pressed_operation::OperationChoice;
use crate::viewport_chrome::l16_animation_action_rows::form_choice;
use crate::viewport_chrome::l16_form_command::L16FormCommand;

const CUT_AWAY_MIDDLE_EIGHTHS: u8 = 4;
const CUT_AWAY_SHALLOWEST_EIGHTHS: u8 = 1;
const CUT_AWAY_DEEPEST_EIGHTHS: u8 = 7;
const SCATTER_COUNTS: [u16; 2] = [200, 2000];

pub fn push_cut_away_choices(tools: &L16ViewportToolsViewState, choices: &mut Vec<OperationChoice>) {
    let depth_eighths = tools.cut_away.map_or(CUT_AWAY_MIDDLE_EIGHTHS, |shown| shown.depth_eighths);

    for axis in CutAwayAxis::ALL.into_iter().filter(|axis| tools.cut_away.is_none_or(|shown| shown.axis != *axis)) {
        let label = format!("Volume · Cut Away Along {}", axis.label());

        choices.push(form_choice(label, L16FormCommand::ShowCutAway { axis, depth_eighths }));
    }

    let Some(shown) = tools.cut_away else { return };

    if shown.depth_eighths < CUT_AWAY_DEEPEST_EIGHTHS {
        let deeper = shown.depth_eighths + 1;
        let command = L16FormCommand::ShowCutAway { axis: shown.axis, depth_eighths: deeper };

        choices.push(form_choice(format!("Cut Away · Deeper ({deeper}/8)"), command));
    }

    if shown.depth_eighths > CUT_AWAY_SHALLOWEST_EIGHTHS {
        let shallower = shown.depth_eighths - 1;
        let command = L16FormCommand::ShowCutAway { axis: shown.axis, depth_eighths: shallower };

        choices.push(form_choice(format!("Cut Away · Shallower ({shallower}/8)"), command));
    }

    choices.push(form_choice("Cut Away · Hide".to_owned(), L16FormCommand::HideCutAway));
}

pub fn push_scatter_choices(tools: &L16ViewportToolsViewState, choices: &mut Vec<OperationChoice>) {
    if tools.scatter_object_count == 0 {
        return;
    }

    for count in SCATTER_COUNTS {
        let label = format!("Scatter · {count} of the {} Selected Objects Here", tools.scatter_object_count);

        choices.push(form_choice(label, L16FormCommand::ScatterSelected { count }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_screen_values::l16_ui_tools::CutAwayView;

    fn identifiers_of(
        tools: &L16ViewportToolsViewState,
        push: fn(&L16ViewportToolsViewState, &mut Vec<OperationChoice>),
    ) -> Vec<String> {
        let mut choices = Vec::new();

        push(tools, &mut choices);

        choices.into_iter().map(|choice| choice.option.identifier).collect()
    }

    #[test]
    fn other_selected_objects_are_offered_for_scattering_two_hundred_or_two_thousand_times() {
        let mut tools = L16ViewportToolsViewState::default();

        assert!(identifiers_of(&tools, push_scatter_choices).is_empty());

        tools.scatter_object_count = 2;

        assert_eq!(identifiers_of(&tools, push_scatter_choices), ["scatter.selected:200", "scatter.selected:2000"]);
    }

    #[test]
    fn a_volume_mesh_offers_its_cut_away_and_a_shown_cut_steps_deeper_shallower_and_hides() {
        let mut tools = L16ViewportToolsViewState::default();
        let hidden = identifiers_of(&tools, push_cut_away_choices);

        for axis in ["X", "Y", "Z"] {
            assert!(hidden.contains(&format!("volume.cut_away:{axis}:4")), "{axis}");
        }

        assert!(!hidden.contains(&"volume.cut_away.hide".to_owned()));

        tools.cut_away =
            Some(CutAwayView { axis: CutAwayAxis::Y, depth_eighths: 7, cut_tetrahedra: 12, over_budget: false });

        let shown = identifiers_of(&tools, push_cut_away_choices);

        assert!(shown.contains(&"volume.cut_away:X:7".to_owned()));
        assert!(!shown.contains(&"volume.cut_away:Y:7".to_owned()));
        assert!(!shown.contains(&"volume.cut_away:Y:8".to_owned()), "7/8 is the deepest cut");
        assert!(shown.contains(&"volume.cut_away:Y:6".to_owned()));
        assert!(shown.contains(&"volume.cut_away.hide".to_owned()));
    }
}
