use melyth_hosting::ffi_screen::melyth_screen_refresh::refresh_reached_areas;
use melyth_interface::tree::read_keys::VIEW_STATE;

use crate::interface_session::InterfaceSession;

impl InterfaceSession {
    pub fn note_views_moved(&mut self) {
        self.melyth.shown_changes.deliver(vec![VIEW_STATE]);
    }

    pub fn refreshed_reached_areas(&mut self) -> bool {
        self.melyth.delivered_published_keys();

        if self.views_animating {
            self.melyth.shown_changes.deliver(vec![VIEW_STATE]);
        }

        let asked = self.areas_asked || self.entry.screen.has_asked_areas();

        if self.melyth.shown_changes.latest() == self.areas_refreshed_through && !asked {
            return false;
        }

        refresh_reached_areas(&mut self.melyth, &mut self.entry);
        self.areas_refreshed_through = self.melyth.shown_changes.latest();
        self.areas_asked = false;

        true
    }
}
