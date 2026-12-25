use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_draw::point_rect::PointRect;

use super::InterfaceScreen;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::screen::screen_area_tree::ScreenEditor;
use crate::screen::window_requests::WindowLayoutRequest;

impl InterfaceScreen {
    pub fn asked_for_window(&mut self, area_id: i64, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, .. } = operation else { return None };

        let request = match *operator {
            OperatorId::SCREEN_AREA_DUPLI => self.duplicate_area_request(area_id),
            OperatorId::WM_WINDOW_NEW => self.new_window_request(),
            OperatorId::WM_WINDOW_NEW_MAIN => self.main_window_request(),
            _ => return None,
        };
        let Some(request) = request else { return Some(false) };

        self.window_requests.push(request);

        Some(true)
    }

    pub(super) fn duplicate_area_request(&self, area_id: i64) -> Option<WindowLayoutRequest> {
        let workspace = self.shown.as_deref()?;
        let screen = self.shown_screen()?;
        let frame = screen.areas().by_id(area_id)?.frame;

        WindowLayoutRequest::duplicating_area(workspace, screen.tree(), area_id, frame)
    }

    fn new_window_request(&self) -> Option<WindowLayoutRequest> {
        let workspace = self.shown.as_deref()?;
        let areas: Vec<(i64, ScreenEditor, PointRect)> =
            self.shown_areas().iter().map(|area| (area.id, area.editor.clone(), area.frame)).collect();

        WindowLayoutRequest::of_biggest_area(workspace, &areas, self.bounds())
    }

    fn main_window_request(&self) -> Option<WindowLayoutRequest> {
        let workspace = self.shown.as_deref()?;
        let screen = self.shown_screen()?;

        Some(WindowLayoutRequest::copying_window(workspace, screen.tree(), self.bounds()))
    }

    pub fn take_window_requests(&mut self) -> Vec<WindowLayoutRequest> {
        std::mem::take(&mut self.window_requests)
    }
}

#[cfg(test)]
mod tests {
    use melyth_action_values::operator_connection::OperatorId;

    use crate::hit_path::pressed_operation::PressedOperation;
    use crate::screen::interface_screen::InterfaceScreen;
    use crate::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
    use crate::screen::window_requests::WindowRole;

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

    fn area_count(screen: &InterfaceScreen) -> usize {
        screen.shown_screen().map(|state| state.tree().area_count()).unwrap_or_default()
    }

    #[test]
    fn duplicate_area_into_new_window_asks_for_a_window_holding_that_area_and_keeps_the_layout() {
        let mut screen = shown_screen();
        let dupli = PressedOperation::of_operator(OperatorId::SCREEN_AREA_DUPLI);

        assert_eq!(screen.asked_for_window(2, &dupli), Some(true));
        assert_eq!(area_count(&screen), 2, "the reference keeps the duplicated area in its own window");

        let asked = screen.take_window_requests();

        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0].role, WindowRole::Child);
        assert_eq!(asked[0].tree, ScreenAreaTree::Area { id: 2, editor: ScreenEditor::Timeline });
        assert!(screen.take_window_requests().is_empty(), "a request is taken once");
    }

    #[test]
    fn new_window_shows_the_biggest_area_and_new_main_window_copies_the_layout() {
        let mut screen = shown_screen();

        assert_eq!(screen.asked_for_window(1, &PressedOperation::of_operator(OperatorId::WM_WINDOW_NEW)), Some(true));
        assert_eq!(
            screen.asked_for_window(1, &PressedOperation::of_operator(OperatorId::WM_WINDOW_NEW_MAIN)),
            Some(true)
        );

        let asked = screen.take_window_requests();

        assert_eq!(asked[0].tree, ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport });
        assert_eq!(asked[1].role, WindowRole::Main);
        assert_eq!(asked[1].tree.area_count(), 2);
    }

    #[test]
    fn other_operators_are_left_to_their_own_routes() {
        let mut screen = shown_screen();

        assert_eq!(screen.asked_for_window(1, &PressedOperation::of_operator(OperatorId::SCREEN_AREA_SPLIT)), None);
        assert!(screen.take_window_requests().is_empty());
    }
}
