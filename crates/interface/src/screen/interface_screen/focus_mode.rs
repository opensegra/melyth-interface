use super::InterfaceScreen;
use crate::screen::window_frames::WindowChrome;

impl InterfaceScreen {
    pub fn is_focus_mode(&self) -> bool {
        self.focus_left_chrome.is_some()
    }

    pub(super) fn toggle_focus_mode(&mut self, area_id: i64) -> bool {
        if let Some(left) = self.focus_left_chrome.take() {
            let restored = self
                .shown_screen_mut()
                .is_some_and(|screen| screen.is_maximized() && screen.toggle_maximized(area_id));

            self.adopt_area_edit(restored);
            self.set_chrome(left);

            return true;
        }

        let Some(screen) = self.shown_screen_mut() else { return false };

        if screen.is_maximized() || !screen.toggle_maximized(area_id) {
            return false;
        }

        self.adopt_area_edit(true);

        let left = self.chrome.clone();
        let focused = WindowChrome { shows_top_bar: false, shows_status_bar: false, ..left.clone() };

        self.focus_left_chrome = Some(left);
        self.set_chrome(focused);

        true
    }
}

#[cfg(test)]
mod tests {
    use melyth_action_values::operator_connection::OperatorId;
    use melyth_action_values::operator_connection::choice::OperatorChoice;
    use melyth_action_values::operator_connection::choice_words::ChoiceWord;

    use crate::hit_path::pressed_operation::PressedOperation;
    use crate::screen::interface_screen::InterfaceScreen;
    use crate::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};

    fn shown_screen() -> InterfaceScreen {
        let mut screen = InterfaceScreen::new(1280.0, 773.0, 2.0);
        let tree = ScreenAreaTree::Split {
            id: 3,
            direction: SplitDirection::Stacked,
            fraction: 0.8,
            first: Box::new(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }),
            second: Box::new(ScreenAreaTree::Area { id: 2, editor: ScreenEditor::Timeline }),
        };

        assert!(screen.show("layout", Some(tree)));

        screen
    }

    fn focus() -> PressedOperation {
        PressedOperation::of_choice(OperatorId::SCREEN_SCREEN_FULL_AREA, OperatorChoice::of_word(ChoiceWord::UseHidePanels))
    }

    #[test]
    fn focus_mode_shows_the_one_area_without_the_top_bar_or_status_bar_and_toggles_back() {
        let mut screen = shown_screen();
        let chrome = screen.chrome().clone();

        assert_eq!(screen.ran_area_tree_operation(1, &focus()), Some(true));
        assert!(screen.is_focus_mode());
        assert!(!screen.chrome().shows_top_bar);
        assert!(!screen.chrome().shows_status_bar);
        assert_eq!(screen.shown_screen().map(|state| state.tree().area_count()), Some(1));

        assert_eq!(screen.ran_area_tree_operation(1, &focus()), Some(true));
        assert!(!screen.is_focus_mode());
        assert_eq!(screen.chrome(), &chrome);
        assert_eq!(screen.shown_screen().map(|state| state.tree().area_count()), Some(2));
    }

    #[test]
    fn back_to_previous_leaves_focus_mode() {
        let mut screen = shown_screen();
        let back = PressedOperation::of_operator(OperatorId::SCREEN_BACK_TO_PREVIOUS);

        assert_eq!(screen.ran_area_tree_operation(1, &focus()), Some(true));
        assert_eq!(screen.ran_area_tree_operation(1, &back), Some(true));
        assert!(!screen.is_focus_mode());
    }
}
