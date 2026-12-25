use std::collections::HashMap;

use melyth_action_values::data_keys::DataKey;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::header_side::HeaderSide;
use crate::layout::region_frame::{PlacedRegion, RegionType};
use crate::layout::region_view::RegionView;
use crate::region::properties_editor::PropertiesEditor;
use crate::screen::area_family::AreaFamily;
use crate::screen::draw_list_translation::{append_translated, translated_targets};
use crate::screen::part_region::PartRegion;
use crate::screen::part_tree_view::PartTreeView;
use crate::screen::screen_area_tree::ScreenEditor;
use crate::tree::placed_tree::PlacedTree;
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

impl PartRegion for PropertiesEditor {
    part_region_identity!();

    fn family(&self) -> AreaFamily {
        AreaFamily::Properties
    }

    fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        PropertiesEditor::respond(self, event)
    }

    fn needs_paint(&self) -> bool {
        PropertiesEditor::needs_paint(self)
    }

    fn forget_painting(&mut self) {
        PropertiesEditor::forget_painting(self)
    }

    fn note_painted(&mut self) {
        PropertiesEditor::note_painted(self)
    }

    fn reads_of(&self, region: RegionType) -> Vec<DataKey> {
        PropertiesEditor::reads_of(self, region)
    }

    fn append_translated_items(
        &mut self,
        target: &mut Vec<DrawItem>,
        _view: &RegionView,
        content: PointRect,
        atlas: &mut TextMeasure,
    ) -> Vec<HitTarget> {
        append_translated(target, self.draw_list(atlas), content);

        translated_targets(&self.elements(), content)
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(self.part_tree_view())
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        PropertiesEditor::header_trees(self)
    }

    fn control_reads(&self) -> HashMap<String, Vec<DataKey>> {
        PropertiesEditor::control_reads(self)
    }

    fn adopt_editor(&mut self, editor: &ScreenEditor) -> bool {
        editor.properties_tab().is_some_and(|tab| self.request_tab(tab))
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        let rail = placed
            .iter()
            .find(|shown| shown.region == RegionType::NavigationBar && shown.rect.is_some())
            .map(|shown| shown.alignment);

        self.set_region_sides(HeaderSide::of_placed(placed), rail);
    }

    fn visible_tabs(&self) -> Option<Vec<(PropertiesTab, bool)>> {
        Some(PropertiesEditor::visible_tabs(self))
    }

    fn toggle_visible_tab(&mut self, tab: PropertiesTab) -> bool {
        PropertiesEditor::toggle_visible_tab(self, tab)
    }

    fn panel_order(&self) -> &[String] {
        PropertiesEditor::panel_order(self)
    }

    fn restore_panel_order(&mut self, order: Vec<String>) {
        PropertiesEditor::restore_panel_order(self, order)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        PropertiesEditor::hovered_tooltip(self).map(str::to_owned)
    }
}
