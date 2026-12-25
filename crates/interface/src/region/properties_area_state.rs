use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

use crate::layout::header_side::HeaderSide;
use crate::layout::region_frame::RegionAlignment;
use crate::region::properties_editor::PropertiesEditor;
use crate::view_state::properties_subject::PropertiesSubject;

impl PropertiesEditor {
    pub fn shown_subject(&self) -> PropertiesSubject {
        let showing = PropertiesSubject::showing(self.chosen_tab());
        let rail_width_points = if self.rail_shown { showing.rail_width_points } else { 0.0 };

        PropertiesSubject {
            hidden: self.hidden_tabs.clone(),
            rail_on_right: self.rail_on_right,
            rail_width_points,
            ..showing
        }
    }

    pub fn set_region_sides(&mut self, header_side: HeaderSide, rail: Option<RegionAlignment>) -> bool {
        let rail_shown = rail.is_some();
        let rail_on_right = rail == Some(RegionAlignment::Right);

        if (self.header_side, self.rail_on_right, self.rail_shown) == (header_side, rail_on_right, rail_shown) {
            return false;
        }

        self.header_side = header_side;
        self.rail_on_right = rail_on_right;
        self.rail_shown = rail_shown;

        let rail_width_points = self.shown_subject().rail_width_points;

        if let Some(navigation) = self.navigation.as_mut() {
            navigation.rail_on_right = rail_on_right;
            navigation.rail_width_points = rail_width_points;
        }

        self.place_frames();

        true
    }

    pub fn visible_tabs(&self) -> Vec<(PropertiesTab, bool)> {
        PropertiesTab::ALL_CASES.iter().map(|tab| (*tab, !self.hidden_tabs.contains(tab))).collect()
    }

    pub fn toggle_visible_tab(&mut self, tab: PropertiesTab) -> bool {
        if !self.hidden_tabs.remove(&tab) {
            self.hidden_tabs.insert(tab);
        }

        self.content_stale = true;
        self.forget_composition();

        true
    }

    pub fn header_side(&self) -> HeaderSide {
        self.header_side
    }

    pub fn rail_on_right(&self) -> bool {
        self.rail_on_right
    }
}
