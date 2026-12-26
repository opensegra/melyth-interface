use super::*;
use crate::host_window::system_reduces_motion;
use melyth_interface::popup::popup_spec::PopupSpec;
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::screen::named_row_menus::list_named_rows;
use melyth_interface::screen::pie_menus::{PieTimings, pie_rows_popup_spec, unfold_as_pie};

impl InterfaceSession {
    pub(super) fn unfolded_pie(&self, spec: &mut PopupSpec) -> bool {
        let timings = PieTimings::of(&self.preferences_state.window.values, system_reduces_motion());

        spec.opened_seconds = self.seconds();

        unfold_as_pie(spec, &timings, self.held_key.clone())
    }

    pub(super) fn open_pie_menu(&mut self, menu: &str, anchor: PointRect, area: Option<i64>) -> bool {
        let Some(area) = area.or_else(|| operator_area_of_screen(&self.entry.screen)) else { return false };
        let Some(mut spec) = pie_rows_popup_spec(menu, anchor, self.entry.screen.bounds()) else { return false };

        list_named_rows(&mut spec, &*self.melyth.engine.published_snapshot());

        let opens = self.on_setting_site(area, |site| site.connect_pie(menu, &mut spec)).unwrap_or(false);

        opens && self.unfolded_pie(&mut spec) && self.popups.open(spec, &mut self.atlas).is_ok()
    }

    pub(super) fn answered_key_release(&mut self, key: &str) -> bool {
        if self.popups.is_empty() {
            return false;
        }

        self.answered_popups(&PopupEvent::KeyReleased { key: key.to_owned() }).unwrap_or(false)
    }
}
