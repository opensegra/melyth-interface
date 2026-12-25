use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_draw::point_rect::RegionPoint;

use super::InterfaceScreen;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{CursorShape, LogicalPointerButton, RegionEvent};
use crate::screen::area_pick::{AreaPick, AreaPickPurpose};
use crate::screen::screen_area_tree::ScreenAreaTree;
use crate::screen::screen_reply::{RouteStop, ScreenReply, ScreenRoute};

const CANCEL_KEY: &str = "escape";

impl InterfaceScreen {
    pub fn began_area_pick(&mut self, area_id: i64, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };
        if !choice.is_empty() {
            return None;
        }

        let purpose = match *operator {
            OperatorId::SCREEN_AREA_JOIN => AreaPickPurpose::Join,
            OperatorId::SCREEN_AREA_SWAP => AreaPickPurpose::Swap,
            _ => return None,
        };
        let in_layout = self.shown_areas().contains_id(area_id);

        if !in_layout {
            return Some(false);
        }

        self.area_pick = Some(AreaPick { source: area_id, purpose });

        Some(true)
    }

    pub fn picking_area(&self) -> Option<AreaPick> {
        self.area_pick
    }

    pub(super) fn picked_area_for(&mut self, event: &RegionEvent) -> Option<ScreenReply> {
        let pick = self.area_pick?;

        let reply = match event {
            RegionEvent::PointerMoved { point, .. } => {
                let cursor =
                    if self.other_area_at(pick, *point).is_some() { CursorShape::Hand } else { CursorShape::Arrow };

                ScreenReply { cursor, ..ScreenReply::default() }
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => ScreenReply::default(),
            RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, .. } => {
                self.area_pick = None;
                self.finish_area_pick(pick, *point)
            }
            RegionEvent::PointerPressed { .. } => self.cancelled_area_pick(),
            RegionEvent::KeyPressed { key, .. } if key == CANCEL_KEY => self.cancelled_area_pick(),
            _ => return None,
        };
        let route = Some(ScreenRoute { stop: Some(RouteStop::PickingArea), ..ScreenRoute::default() });

        Some(ScreenReply { route, ..reply })
    }

    fn other_area_at(&self, pick: AreaPick, point: RegionPoint) -> Option<i64> {
        let over = self.area_id_at(point)?;

        (over != pick.source && self.shown_areas().contains_id(over)).then_some(over)
    }

    fn cancelled_area_pick(&mut self) -> ScreenReply {
        self.area_pick = None;

        ScreenReply { redraw: true, ..ScreenReply::default() }
    }

    fn finish_area_pick(&mut self, pick: AreaPick, point: RegionPoint) -> ScreenReply {
        let edited = self.other_area_at(pick, point).and_then(|other| self.picked_edit(pick, other));
        let changed = self.shown_screen_mut().is_some_and(|screen| screen.edit_tree(edited));

        self.adopt_area_edit(changed);

        ScreenReply { redraw: true, areas_moved: changed, ..ScreenReply::default() }
    }

    fn picked_edit(&self, pick: AreaPick, other: i64) -> Option<ScreenAreaTree> {
        let tree = self.shown_screen()?.tree();

        match pick.purpose {
            AreaPickPurpose::Join => tree.joining_areas(pick.source, other),
            AreaPickPurpose::Swap => tree.swapping_editors(pick.source, other),
        }
    }
}

#[cfg(test)]
mod tests {
    use melyth_action_values::operator_connection::OperatorId;
    use melyth_interface_draw::point_rect::RegionPoint;

    use crate::hit_path::pressed_operation::PressedOperation;
    use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
    use crate::screen::area_pick::{AreaPick, AreaPickPurpose};
    use crate::screen::interface_screen::InterfaceScreen;
    use crate::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
    use crate::screen::screen_reply::RouteStop;

    fn shown_screen() -> InterfaceScreen {
        let mut screen = InterfaceScreen::new(1280.0, 773.0, 2.0);
        let tree = ScreenAreaTree::Split {
            id: 3,
            direction: SplitDirection::Stacked,
            fraction: 0.6,
            first: Box::new(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }),
            second: Box::new(ScreenAreaTree::Area { id: 2, editor: ScreenEditor::Timeline }),
        };

        assert!(screen.show("layout", Some(tree)));

        screen
    }

    fn centre_of(screen: &InterfaceScreen, area_id: i64) -> RegionPoint {
        let frame = screen.shown_areas().iter().find(|area| area.id == area_id).map(|area| area.frame);
        let frame = frame.expect("the area is shown");

        RegionPoint { x: frame.x + 0.5 * frame.width, y: frame.y + 0.5 * frame.height }
    }

    fn clicked(screen: &mut InterfaceScreen, point: RegionPoint) -> bool {
        let modifiers = KeyModifiers::default();
        let pressed = screen.respond(&RegionEvent::PointerPressed {
            point,
            button: LogicalPointerButton::Primary,
            modifiers,
            clicks: 1,
        });
        let released =
            screen.respond(&RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers });

        assert_eq!(pressed.route.and_then(|route| route.stop), Some(RouteStop::PickingArea));

        released.areas_moved
    }

    fn editor_of(screen: &InterfaceScreen, area_id: i64) -> Option<ScreenEditor> {
        screen.shown_screen().and_then(|state| state.tree().editor_of(area_id).cloned())
    }

    #[test]
    fn swap_from_a_menu_waits_for_the_other_area_and_swaps_on_its_click() {
        let mut screen = shown_screen();
        let swap = PressedOperation::of_operator(OperatorId::SCREEN_AREA_SWAP);

        assert_eq!(screen.began_area_pick(1, &swap), Some(true));
        assert_eq!(screen.picking_area(), Some(AreaPick { source: 1, purpose: AreaPickPurpose::Swap }));

        let other = centre_of(&screen, 2);

        assert!(clicked(&mut screen, other));
        assert_eq!(editor_of(&screen, 1), Some(ScreenEditor::Timeline));
        assert_eq!(editor_of(&screen, 2), Some(ScreenEditor::Viewport));
        assert_eq!(screen.picking_area(), None);
    }

    #[test]
    fn join_from_a_menu_joins_the_picked_neighbour_into_the_area() {
        let mut screen = shown_screen();
        let join = PressedOperation::of_operator(OperatorId::SCREEN_AREA_JOIN);

        assert_eq!(screen.began_area_pick(1, &join), Some(true));

        let other = centre_of(&screen, 2);

        assert!(clicked(&mut screen, other));
        assert_eq!(screen.shown_screen().map(|state| state.tree().area_count()), Some(1));
        assert_eq!(editor_of(&screen, 1), Some(ScreenEditor::Viewport));
    }

    #[test]
    fn a_click_on_the_area_itself_or_escape_leaves_the_layout_unchanged() {
        let mut screen = shown_screen();
        let swap = PressedOperation::of_operator(OperatorId::SCREEN_AREA_SWAP);

        assert_eq!(screen.began_area_pick(1, &swap), Some(true));

        let itself = centre_of(&screen, 1);

        assert!(!clicked(&mut screen, itself));
        assert_eq!(editor_of(&screen, 1), Some(ScreenEditor::Viewport));

        assert_eq!(screen.began_area_pick(1, &swap), Some(true));
        screen.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: KeyModifiers::default() });

        assert_eq!(screen.picking_area(), None);
        assert_eq!(editor_of(&screen, 2), Some(ScreenEditor::Timeline));
    }
}
