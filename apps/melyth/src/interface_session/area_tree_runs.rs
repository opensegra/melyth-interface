use super::*;

impl InterfaceSession {
    pub(super) fn ran_screen_operation(&mut self, operation: &PressedOperation, area: Option<i64>) -> Option<bool> {
        if let PressedOperation::InArea { area, operation } = operation {
            return self.ran_screen_operation(operation, Some(*area));
        }

        let area = area.or_else(|| self.entry.screen.every_shown_area().next().map(|shown| shown.id))?;

        if let Some(asked) = self.entry.screen.asked_for_window(area, operation) {
            if asked {
                self.entry.hosts.record_operator(&operation.control_id());
            }

            return Some(asked);
        }

        if let Some(opened) = self.opened_shelf_popover(operation) {
            return Some(opened);
        }

        if let Some(began) = self.entry.screen.began_area_pick(area, operation) {
            return Some(began);
        }

        let changed = self.entry.screen.ran_area_tree_operation(area, operation)?;

        if changed {
            self.entry.hosts.record_operator(&operation.control_id());
            self.refreshed_areas();
            self.repaint_every_region();
        }

        Some(changed)
    }

    pub fn status_bar_hidden(&self) -> bool {
        !self.entry.screen.chrome().shows_status_bar
    }

    pub fn area_maximized(&self) -> bool {
        self.entry.screen.shown_screen().is_some_and(|screen| screen.is_maximized())
    }
}
