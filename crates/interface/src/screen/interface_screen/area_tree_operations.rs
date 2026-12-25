use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;

use std::collections::HashSet;

use super::InterfaceScreen;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::region_frame::RegionType;
use crate::screen::area_tree_edits::HALF_SPLIT_FRACTION;
use crate::screen::melyth_screen_tree::screen_editor_of_kind;
use crate::screen::screen_area::ScreenArea;
use crate::screen::screen_area_tree::{KeptSettings, SplitDirection};
use crate::screen::screen_place::ScreenPlace;
use crate::view_state::melyth_screen_hosts::AreaKey;

impl InterfaceScreen {
    pub fn kept_settings(&self) -> HashSet<(AreaKey, KeptSettings)> {
        self.screens
            .iter()
            .flat_map(|(workspace, screen)| {
                screen
                    .placed_editors()
                    .into_iter()
                    .filter_map(|(area, editor)| Some(((workspace.clone(), area), editor.kept_settings()?)))
            })
            .collect()
    }

    pub fn ran_area_tree_operation(&mut self, area_id: i64, operation: &PressedOperation) -> Option<bool> {
        match operation {
            PressedOperation::InArea { area, operation } => return self.ran_area_tree_operation(*area, operation),
            PressedOperation::ToggleAreaRegion { region } => return Some(self.toggle_area_region(area_id, *region)),
            PressedOperation::SwitchEditor(switch) => {
                let shown = screen_editor_of_kind(switch.editor());

                return Some(shown.is_some_and(|editor| self.show_editor_in_area(area_id, &editor)));
            }
            PressedOperation::FlipRegion { region } => return Some(self.flip_area_region(area_id, *region)),
            PressedOperation::ToggleVisibleTab { tab } => {
                return Some(self.area_mut(area_id).is_some_and(|area| area.region_mut().toggle_visible_tab(*tab)));
            }
            _ => {}
        }

        let PressedOperation::Operator { operator, choice } = operation else { return None };

        if *operator == OperatorId::SCREEN_SCREEN_FULL_AREA && choice.names(ChoiceWord::UseHidePanels) {
            return Some(self.toggle_focus_mode(area_id));
        }

        if *operator == OperatorId::SCREEN_HEADER_TOGGLE_MENUS {
            return Some(self.area_mut(area_id).is_some_and(ScreenArea::toggle_header_menus));
        }

        if *operator == OperatorId::SCREEN_REGION_TOGGLE {
            return Some(self.toggle_named_region(area_id, choice));
        }

        let focus_mode_on = self.is_focus_mode();
        let screen = self.shown_screen_mut()?;

        let changed = match *operator {
            OperatorId::SCREEN_AREA_SPLIT => {
                let direction = if choice.names(ChoiceWord::Vertical) {
                    SplitDirection::SideBySide
                } else {
                    SplitDirection::Stacked
                };
                let edited = screen.tree().split_at_area(area_id, direction, HALF_SPLIT_FRACTION);

                screen.edit_tree(edited)
            }
            OperatorId::SCREEN_AREA_CLOSE => {
                let edited = screen.tree().closing_area(area_id);

                screen.edit_tree(edited)
            }
            OperatorId::SCREEN_SCREEN_FULL_AREA if choice.is_empty() => screen.toggle_maximized(area_id),
            OperatorId::SCREEN_BACK_TO_PREVIOUS if focus_mode_on => {
                return Some(self.toggle_focus_mode(area_id));
            }
            OperatorId::SCREEN_BACK_TO_PREVIOUS => screen.is_maximized() && screen.toggle_maximized(area_id),
            _ => return None,
        };

        self.adopt_area_edit(changed);

        Some(changed)
    }

    fn toggle_named_region(&mut self, area_id: i64, choice: &OperatorChoice) -> bool {
        if !choice.is_empty() {
            let named = RegionType::of_reference_name(&choice.text().to_uppercase());

            return named.is_some_and(|region| self.toggle_area_region(area_id, region));
        }

        match self.pointer_place() {
            ScreenPlace::Region { area, region } => self.toggle_area_region(area, region),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use melyth_action_values::operator_connection::OperatorId;
    use melyth_action_values::operator_connection::choice::OperatorChoice;
    use melyth_action_values::operator_connection::choice_words::ChoiceWord;

    use crate::hit_path::pressed_operation::PressedOperation;
    use crate::layout::region_frame::RegionType;
    use crate::screen::interface_screen::InterfaceScreen;
    use crate::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};

    fn two_areas() -> ScreenAreaTree {
        ScreenAreaTree::Split {
            id: 3,
            direction: SplitDirection::Stacked,
            fraction: 0.8,
            first: Box::new(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }),
            second: Box::new(ScreenAreaTree::Area { id: 2, editor: ScreenEditor::Timeline }),
        }
    }

    fn shown_screen() -> InterfaceScreen {
        let mut screen = InterfaceScreen::new(1280.0, 773.0, 2.0);

        assert!(screen.show("layout", Some(two_areas())));

        screen
    }

    fn area_count(screen: &InterfaceScreen) -> usize {
        screen.shown_screen().map(|state| state.tree().area_count()).unwrap_or_default()
    }

    #[test]
    fn a_vertical_split_adds_an_area_beside_the_pressed_one() {
        let mut screen = shown_screen();
        let split =
            PressedOperation::of_choice(OperatorId::SCREEN_AREA_SPLIT, OperatorChoice::of_word(ChoiceWord::Vertical));

        assert_eq!(screen.ran_area_tree_operation(1, &split), Some(true));
        assert_eq!(area_count(&screen), 3);
        assert_eq!(screen.shown_screen().map(|state| state.areas().len()), Some(3));
    }

    #[test]
    fn a_region_toggle_hides_and_shows_the_region_it_names() {
        let mut screen = shown_screen();
        let toggle = |region: &str| {
            PressedOperation::of_choice(OperatorId::SCREEN_REGION_TOGGLE, OperatorChoice::parse_choice(region))
        };
        let tools_shown =
            |screen: &InterfaceScreen| screen.shown_area(1).map(|area| area.is_region_shown(RegionType::Tools));
        let before = tools_shown(&screen);

        assert_eq!(screen.ran_area_tree_operation(1, &toggle("tools")), Some(true));
        assert_ne!(tools_shown(&screen), before);
        assert_eq!(screen.ran_area_tree_operation(1, &toggle("tools")), Some(true));
        assert_eq!(tools_shown(&screen), before);
        assert_eq!(screen.ran_area_tree_operation(1, &toggle("sideways")), Some(false));
    }

    #[test]
    fn closing_an_area_leaves_its_sibling_alone_in_the_window() {
        let mut screen = shown_screen();
        let close = PressedOperation::of_operator(OperatorId::SCREEN_AREA_CLOSE);

        assert_eq!(screen.ran_area_tree_operation(2, &close), Some(true));
        assert_eq!(
            screen.shown_screen().map(|state| state.tree().clone()),
            Some(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport })
        );
        assert_eq!(screen.ran_area_tree_operation(1, &close), Some(false), "the last area stays");
    }

    #[test]
    fn maximize_shows_one_area_and_back_to_previous_restores_the_layout() {
        let mut screen = shown_screen();
        let maximize = PressedOperation::of_operator(OperatorId::SCREEN_SCREEN_FULL_AREA);
        let back = PressedOperation::of_operator(OperatorId::SCREEN_BACK_TO_PREVIOUS);

        assert_eq!(screen.ran_area_tree_operation(2, &back), Some(false), "nothing is maximized yet");
        assert_eq!(screen.ran_area_tree_operation(2, &maximize), Some(true));
        assert_eq!(area_count(&screen), 1);
        assert!(screen.shown_screen().is_some_and(|state| state.is_maximized()));

        assert_eq!(screen.ran_area_tree_operation(2, &back), Some(true));
        assert_eq!(screen.shown_screen().map(|state| state.tree().clone()), Some(two_areas()));
        assert_eq!(screen.ran_area_tree_operation(1, &maximize), Some(true));
        assert_eq!(screen.ran_area_tree_operation(1, &maximize), Some(true), "a second toggle restores");
        assert_eq!(area_count(&screen), 2);
    }

    #[test]
    fn an_operator_outside_the_area_tree_is_left_to_the_app() {
        let mut screen = shown_screen();
        let splash = PressedOperation::of_operator(OperatorId::WM_SPLASH);

        assert_eq!(screen.ran_area_tree_operation(1, &splash), None);
    }
}
