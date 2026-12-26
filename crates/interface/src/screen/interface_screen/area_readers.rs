use std::collections::BTreeSet;

use melyth_action_values::data_keys::DataKey;

use super::InterfaceScreen;
use crate::screen::area_reader_index::AreaReaders;
use crate::screen::part_region::PartRegion;
use crate::screen::screen_area::ScreenArea;

impl InterfaceScreen {
    pub fn areas_reading<Key: Into<DataKey> + Copy>(&mut self, changed: &[Key]) -> BTreeSet<i64> {
        self.indexed_readers();

        let mut reached = self.area_readers.areas_reached_by(changed, &self.window_tree);

        if !reached.is_empty() {
            let shown = self.every_shown_area_id();

            reached.retain(|area_id| shown.contains(area_id));
        }

        reached.extend(std::mem::take(&mut self.asked_areas));

        reached
    }

    pub fn every_shown_area_id(&self) -> BTreeSet<i64> {
        self.every_shown_area().map(|area| area.id).collect()
    }

    pub fn point_at_area(&mut self, area_id: i64) {
        self.enter_area(Some(area_id));
    }

    pub(super) fn enter_area(&mut self, area: Option<i64>) {
        if self.hovered_area == area {
            return;
        }

        self.leave_hovered_area();
        self.hovered_area = area;
        self.show_hovered_area();
    }

    pub fn leave_hovered_area(&mut self) {
        if let Some(area) = self.hovered_area.take() {
            self.route_to_area(area, &RegionEvent::PointerLeft);
            self.show_hovered_area();
        }
    }

    fn show_hovered_area(&mut self) {
        let hovered = self.hovered_area;

        if let Some(screen) = self.shown.as_ref().and_then(|shown| self.screens.get_mut(shown)) {
            screen.show_active_area(hovered);
        }

        self.note_window_changed();
    }

    pub fn ask_area(&mut self, area_id: i64) {
        self.asked_areas.insert(area_id);
    }

    pub fn ask_areas_holding<Region: PartRegion>(&mut self) {
        let holding: Vec<i64> = self
            .every_shown_area()
            .filter(|area| area.typed_region::<Region>().is_some())
            .map(|area| area.id)
            .collect();

        self.asked_areas.extend(holding);
    }

    pub fn has_asked_areas(&self) -> bool {
        !self.asked_areas.is_empty()
    }

    pub fn is_area_asked(&self, area_id: i64) -> bool {
        self.asked_areas.contains(&area_id)
    }

    pub fn ask_window_areas(&mut self) {
        let window_ids: Vec<i64> = self.window_areas.iter().map(|area| area.id).collect();

        self.asked_areas.extend(window_ids);
    }

    pub fn note_area_read(&mut self, area_id: i64) {
        let laid_out = self.shown_area(area_id).is_some_and(|area| area.widget_tree().is_built());

        if laid_out {
            self.area_readers.mark_read(area_id);
        }
    }

    pub fn note_readers_changed(&mut self) {
        self.area_readers.mark_stale();
    }

    pub fn shown_area_mut(&mut self, area_id: i64) -> Option<&mut ScreenArea> {
        let in_window = self.window_areas.by_id(area_id).is_some();

        match in_window {
            true => self.window_areas.by_id_mut(area_id),
            false => self.shown.as_ref().and_then(|id| self.screens.get_mut(id))?.area_mut(area_id),
        }
    }

    fn indexed_readers(&mut self) {
        if !self.area_readers.is_stale() {
            return;
        }

        self.area_readers = AreaReaders::of_areas(self.every_shown_area());
    }
}
