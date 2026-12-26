use crate::layout::header_side::in_strip_rows;
use melyth_interface_draw::point_rect::RegionPoint;

use super::ViewportChromeRegion;
use crate::hit_path::region_event::{RegionEvent, RegionReply};

impl ViewportChromeRegion {
    pub(super) fn respond_in_tab_wheel(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        let RegionEvent::ModifiedScroll { point, delta_y_points, modifiers, .. } = event else { return None };

        if !modifiers.control || !self.sidebar_holds(*point) {
            return None;
        }

        let stepped = self.tab_wheel.rolled(self.panels.sidebar_tab, &self.panels.shown_tabs(), *delta_y_points);

        self.passes_through = false;

        let Some(tab) = stepped else { return Some(RegionReply::default()) };

        self.panels.show_sidebar_tab(tab);
        self.forget_layout();

        Some(RegionReply { redraw: true, ..RegionReply::default() })
    }

    fn sidebar_holds(&self, point: RegionPoint) -> bool {
        let Some(width_points) = self.panels.regions.sidebar_width_points else { return false };

        !in_strip_rows(self.header_bar(), point) && point.x >= self.view.width_points - width_points
    }
}
