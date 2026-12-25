use melyth_interface_draw::point_rect::RegionPoint;

use super::InterfaceScreen;
use crate::hit_path::region_event::{CursorShape, RegionEvent};
use crate::screen::area_reader_index::AreaReaders;
use crate::screen::corner_drag::{CornerAction, CornerDrag, corner_action_of, split_fraction_at};
use crate::screen::screen_area_tree::ScreenAreaTree;
use crate::screen::screen_reply::ScreenReply;

impl InterfaceScreen {
    pub(super) fn start_corner_drag(&mut self, area: i64, event: &RegionEvent) {
        let RegionEvent::PointerPressed { point, modifiers, .. } = event else { return };

        self.dragged_corner = Some(CornerDrag { area, start: *point, modifiers: *modifiers });
    }

    pub(super) fn finish_corner_drag(&mut self, drag: CornerDrag, point: RegionPoint) -> ScreenReply {
        let over = self.area_id_at(point);
        let action = corner_action_of(&drag, point, over);

        if action == Some(CornerAction::DuplicateIntoWindow) {
            let asked = self.duplicate_area_request(drag.area);
            let opens = asked.is_some();

            self.window_requests.extend(asked);

            return ScreenReply { redraw: opens, cursor: CursorShape::Hand, ..ScreenReply::default() };
        }

        let edited = action.and_then(|action| self.corner_edit(&drag, action, point));
        let changed = self.shown_screen_mut().is_some_and(|screen| screen.edit_tree(edited));

        self.adopt_area_edit(changed);

        ScreenReply { redraw: changed, areas_moved: changed, cursor: CursorShape::Hand, ..ScreenReply::default() }
    }

    fn corner_edit(&self, drag: &CornerDrag, action: CornerAction, point: RegionPoint) -> Option<ScreenAreaTree> {
        let screen = self.shown_screen()?;
        let tree = screen.tree();

        match action {
            CornerAction::Split(direction) => {
                let frame = screen.areas().by_id(drag.area)?.frame;
                let fraction = split_fraction_at(frame, direction, point)?;

                tree.split_at_area(drag.area, direction, fraction)
            }
            CornerAction::Join { removed } => tree.joining_areas(drag.area, removed),
            CornerAction::Swap { other } => tree.swapping_editors(drag.area, other),
            CornerAction::DuplicateIntoWindow => None,
        }
    }

    pub(super) fn adopt_area_edit(&mut self, changed: bool) {
        if !changed {
            return;
        }

        self.area_readers = AreaReaders::default();
        self.sync_docks();
        self.note_window_changed();
    }
}

#[cfg(test)]
mod tests {
    use melyth_interface_draw::point_rect::RegionPoint;

    use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
    use crate::screen::interface_screen::InterfaceScreen;
    use crate::screen::screen_area_tree::{CORNER_REACH_POINTS, ScreenAreaTree, ScreenEditor, corner_zones_of};

    #[test]
    fn a_corner_dragged_into_its_own_area_splits_the_shown_workspace() {
        let mut screen = InterfaceScreen::new(1280.0, 773.0, 2.0);

        assert!(screen.show("layout", Some(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport })));

        let frame = screen.shown_screen().and_then(|state| state.areas().first()).map(|area| area.frame);
        let frame = frame.expect("the shown layout holds its one area");
        let zone = corner_zones_of(frame, CORNER_REACH_POINTS)[0];
        let start = RegionPoint { x: zone.x + 0.5 * zone.width, y: zone.y + 0.5 * zone.height };
        let end = RegionPoint { x: frame.x + 0.5 * frame.width, y: start.y - 4.0 };
        let modifiers = KeyModifiers::default();

        screen.respond(&RegionEvent::PointerPressed {
            point: start,
            button: LogicalPointerButton::Primary,
            modifiers,
            clicks: 1,
        });

        let released = screen.respond(&RegionEvent::PointerReleased {
            point: end,
            button: LogicalPointerButton::Primary,
            modifiers,
        });

        assert!(released.areas_moved);
        assert_eq!(screen.shown_screen().map(|state| state.tree().area_count()), Some(2));
    }

    #[test]
    fn a_shift_drag_from_a_corner_asks_for_a_window_duplicating_the_area() {
        let mut screen = InterfaceScreen::new(1280.0, 773.0, 2.0);

        assert!(screen.show("layout", Some(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport })));

        let frame = screen.shown_screen().and_then(|state| state.areas().first()).map(|area| area.frame);
        let frame = frame.expect("the shown layout holds its one area");
        let zone = corner_zones_of(frame, CORNER_REACH_POINTS)[0];
        let start = RegionPoint { x: zone.x + 0.5 * zone.width, y: zone.y + 0.5 * zone.height };
        let end = RegionPoint { x: frame.x + 0.5 * frame.width, y: start.y - 40.0 };
        let modifiers = KeyModifiers { shift: true, ..KeyModifiers::default() };

        screen.respond(&RegionEvent::PointerPressed {
            point: start,
            button: LogicalPointerButton::Primary,
            modifiers,
            clicks: 1,
        });
        screen.respond(&RegionEvent::PointerReleased { point: end, button: LogicalPointerButton::Primary, modifiers });

        let asked = screen.take_window_requests();

        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0].tree, ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport });
        assert_eq!(asked[0].frame, frame);
        assert_eq!(screen.shown_screen().map(|state| state.tree().area_count()), Some(1));
    }
}
