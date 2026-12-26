use super::*;
use melyth_interface::named_panels::named_panel::{NamedPanel, NamingPlace};
use melyth_interface::popup::hosted_key::HostedKey;
use melyth_interface::screen::melyth_popup_hosted::hosted_popover_spec;
use melyth_interface::screen::naming_place_of_area::naming_place_of;

impl InterfaceSession {
    fn naming_place(&self, area: Option<i64>) -> NamingPlace {
        let workspace = self.shown_workspace().unwrap_or_default();

        naming_place_of(&self.entry, &workspace, area)
    }

    pub(super) fn opened_named_panel(&mut self, panel_id: &str, area: Option<i64>) -> Option<bool> {
        let panel = NamedPanel::of_panel(panel_id)?;
        let place = self.naming_place(area.or_else(|| self.entry.screen.keyed_area()));
        let bounds = self.entry.screen.bounds();
        let anchor = self.last_pointer_point.map_or(bounds, |point| PointRect::new(point.x, point.y, 0.0, 0.0));
        let spec = hosted_popover_spec(HostedKey::Panel { panel, place }, anchor, bounds);

        if self.popups.open(spec, &mut self.atlas).is_err() {
            return Some(false);
        }

        self.pumped_hosted_popups();

        Some(true)
    }

    pub(super) fn ran_named_panel(&mut self, operation: &PressedOperation) -> Option<bool> {
        let (PressedOperation::Menu { menu: panel } | PressedOperation::Popover { panel }) = operation else {
            return None;
        };

        self.opened_named_panel(panel, None)
    }
}
