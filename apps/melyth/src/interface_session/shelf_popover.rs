use super::*;
use melyth_hosting::ffi_screen::brush_shelf_popover::{applied_brush_shelf_pick, brush_shelf_popover_spec};
use melyth_interface::hit_path::menu_choice::MenuChoice;

const POINTER_ANCHOR_POINTS: f32 = 1.0;

impl InterfaceSession {
    pub(super) fn opened_shelf_popover(&mut self, operation: &PressedOperation) -> Option<bool> {
        if operation.operator() != Some(OperatorId::WM_CALL_ASSET_SHELF_POPOVER) {
            return None;
        }

        let bounds = self.entry.screen.bounds();
        let anchor = self
            .last_pointer_point
            .map_or(bounds, |point| PointRect::new(point.x, point.y, POINTER_ANCHOR_POINTS, POINTER_ANCHOR_POINTS));
        let Some(spec) = brush_shelf_popover_spec(&mut self.melyth, &mut self.entry.hosts, anchor, bounds) else {
            return Some(false);
        };

        Some(self.popups.open(spec, &mut self.atlas).is_ok())
    }

    pub(super) fn took_shelf_popover_pick(&mut self, closed: &RegionEvent) -> bool {
        let RegionEvent::MenuChosen { choice: MenuChoice::Region(PressedOperation::AssetShelf(pick)), .. } = closed
        else {
            return false;
        };

        if applied_brush_shelf_pick(&mut self.melyth, &mut self.entry.hosts, pick) {
            self.refreshed_areas();
        }

        true
    }
}
