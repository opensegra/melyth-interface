use super::DrawList;
use super::InterfaceScreen;
use super::PaintTally;
use super::PointRect;
use super::ScreenArea;
use super::ScreenState;
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::screen::area_reader_index::AreaReaders;
use crate::screen::paint_group::{GAPS_GROUP, PaintGroup, ScreenPaint};
use crate::screen::screen_state::gap_items_of;
use std::collections::BTreeSet;

impl InterfaceScreen {
    pub fn needs_paint(&self) -> bool {
        !self.window_painted
            || self.changed_since_paint
            || self.window_areas.iter().any(ScreenArea::needs_paint)
            || self.shown_screen().is_some_and(ScreenState::needs_paint)
    }

    pub fn step_region_blend(&mut self) -> bool {
        let mut blending = false;

        for area in &mut self.window_areas {
            blending |= area.step_region_blend();
        }

        if let Some(screen) = self.shown.as_ref().and_then(|id| self.screens.get_mut(id)) {
            blending |= screen.step_region_blend();
        }

        if blending {
            self.note_window_changed();
        }

        blending
    }

    pub fn paint_tally(&self) -> PaintTally {
        self.tally
    }

    pub fn forget_paint_tally(&mut self) {
        self.tally = PaintTally::default();
    }

    pub fn composed(&mut self, atlas: &mut TextMeasure) -> Option<&DrawList> {
        let window_changed = self.window_areas.iter().any(ScreenArea::needs_paint);
        let tree_changed = self.shown_screen().is_some_and(ScreenState::needs_paint);
        if self.composed_current && !window_changed && !tree_changed {
            self.tally.noted_reuse();

            return Some(&self.composed);
        }

        let relaid: Vec<PointRect> =
            self.every_shown_area().filter(|area| area.needs_paint()).map(|area| area.frame).collect();
        let shown_areas = self.every_shown_area().count();
        let mut items = std::mem::take(&mut self.composed.items);

        items.clear();
        items.extend(gap_items_of(&self.window_areas, self.hovered_area, &self.theme));
        if let Some(screen) = self.shown.as_ref().and_then(|id| self.screens.get_mut(id)) {
            items.extend_from_slice(&screen.composed(&mut self.window_tree, &self.theme, atlas).items);
        }

        for area in &mut self.window_areas {
            area.append_items(&mut self.window_tree, &mut items, atlas);
        }

        self.keep_shown_areas_on_window_tree();
        self.area_readers = AreaReaders::default();
        self.tally.noted_compose(self.bounds(), &relaid, shown_areas, items.len());
        self.composed.items = items;
        self.composed_current = true;

        Some(&self.composed)
    }

    pub fn painted_groups(&mut self, atlas: &mut TextMeasure) -> ScreenPaint {
        let mut paint = ScreenPaint::default();
        let mut gaps = gap_items_of(&self.window_areas, self.hovered_area, &self.theme);

        if let Some(screen) = self.shown.as_ref().and_then(|id| self.screens.get(id)) {
            gaps.extend(screen.overlay_items(&self.theme));
        }

        match gaps == self.painted_gaps && self.window_painted {
            true => paint.keep(GAPS_GROUP),
            false => {
                self.painted_gaps.clone_from(&gaps);
                paint.push(PaintGroup { id: GAPS_GROUP, bounds: self.bounds(), items: gaps });
            }
        }

        let repaints_all = !self.window_painted;
        let mut readers_changed = false;
        let shown_areas = self.shown.as_ref().and_then(|id| self.screens.get_mut(id)).map(|screen| screen.areas_mut());
        let areas = shown_areas.into_iter().flatten().chain(self.window_areas.iter_mut());

        for area in areas {
            if repaints_all {
                area.forget_painting();
            }

            readers_changed |= area.add_painted_widgets(&mut self.window_tree, &mut paint, atlas);
        }

        self.keep_shown_areas_on_window_tree();
        self.composed_current = false;

        if readers_changed {
            self.area_readers = AreaReaders::default();
        }

        paint
    }

    fn keep_shown_areas_on_window_tree(&mut self) {
        let shown: BTreeSet<i64> = self.every_shown_area().map(|area| area.id).collect();

        self.window_tree.keep_areas(&shown);
    }

    pub(super) fn note_window_changed(&mut self) {
        self.composed_current = false;
        self.changed_since_paint = true;
    }

    pub fn note_painted(&mut self) {
        self.window_painted = true;
        self.changed_since_paint = false;
        for area in &mut self.window_areas {
            area.note_painted();
        }

        if let Some(screen) = self.shown_screen_mut() {
            screen.note_painted();
        }
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        self.window_painted = false;
        self.note_window_changed();
        for area in &mut self.window_areas {
            area.forget_painting();
        }

        for screen in self.screens.values_mut() {
            screen.forget_painting();
        }
    }
}
