use melyth_action_values::data_keys::DataKey;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::region_frame::{PlacedRegion, RegionType};
use crate::layout::region_view::RegionView;
use crate::screen::area_family::AreaFamily;
use crate::screen::part_region::{PartRegion, append_laid_out};
use crate::screen::part_tree_view::PartTreeView;
use crate::screen::preferences_area::PreferencesArea;

impl PartRegion for PreferencesArea {
    part_region_identity!();

    fn family(&self) -> AreaFamily {
        AreaFamily::Preferences
    }

    fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        PreferencesArea::respond(self, event)
    }

    fn needs_paint(&self) -> bool {
        PreferencesArea::needs_paint(self)
    }

    fn forget_painting(&mut self) {
        PreferencesArea::forget_painting(self)
    }

    fn note_painted(&mut self) {
        PreferencesArea::note_painted(self)
    }

    fn reads_of(&self, region: RegionType) -> Vec<DataKey> {
        PreferencesArea::reads_of(self, region)
    }

    fn append_translated_items(
        &mut self,
        target: &mut Vec<DrawItem>,
        _view: &RegionView,
        content: PointRect,
        atlas: &mut TextMeasure,
    ) -> Vec<HitTarget> {
        let laid = self.laid_out(content, atlas);

        append_laid_out(target, laid, content)
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(self.sectioned_tree(), None))
    }

    fn hovered_tooltip(&self) -> Option<String> {
        PreferencesArea::hovered_tooltip(self)
    }

    fn hide_header(&mut self) {
        PreferencesArea::hide_header(self)
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        PreferencesArea::set_shows_menus(self, shows_menus)
    }

    fn draws_region_frames(&self) -> bool {
        true
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        self.adopt_placed_regions(placed)
    }

    fn shows_execute_when_header_hidden(&self) -> bool {
        true
    }
}
