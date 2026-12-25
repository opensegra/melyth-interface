use crate::layout::header_side::HeaderSide;
use crate::layout::region_frame::{PlacedRegion, RegionAlignment, RegionType};
use crate::screen::area_family::AreaFamily;
use crate::screen::part_region::PartRegion;
use crate::screen::part_tree_view::PartTreeView;
use crate::text_editors::console_region::ConsoleRegion;
use crate::text_editors::info_region::InfoRegion;
use crate::text_editors::text_editor_region::TextEditorRegion;
use crate::text_editors::text_editors_colours::{console_back, info_back, text_back};
use crate::tree::placed_tree::PlacedTree;

impl PartRegion for TextEditorRegion {
    part_region_identity!();
    part_region_laid_out!(TextEditorRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::Text
    }

    fn draws_region_frames(&self) -> bool {
        true
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(TextEditorRegion::part_tree(self), Some(text_back())))
    }

    fn body_trees(&self) -> Vec<&PlacedTree> {
        TextEditorRegion::body_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        TextEditorRegion::header_trees(self)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        TextEditorRegion::hovered_tooltip(self)
    }

    fn sidebar_shown(&self) -> Option<bool> {
        Some(self.shows_sidebar())
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        TextEditorRegion::set_shows_menus(self, shows_menus);
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        let footer_on_top =
            placed.iter().any(|shown| shown.region == RegionType::Footer && shown.alignment == RegionAlignment::Top);

        let rect_of =
            |region: RegionType| placed.iter().find(|shown| shown.region == region).and_then(|shown| shown.rect);

        self.set_region_sides(HeaderSide::of_placed(placed), footer_on_top);
        self.set_regions_shown(rect_of(RegionType::Footer).is_some(), rect_of(RegionType::Ui).map(|rect| rect.width));
    }
}

impl PartRegion for ConsoleRegion {
    part_region_identity!();
    part_region_laid_out!(ConsoleRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::Console
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(ConsoleRegion::part_tree(self), Some(console_back())))
    }

    fn body_trees(&self) -> Vec<&PlacedTree> {
        ConsoleRegion::body_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        ConsoleRegion::header_trees(self)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        ConsoleRegion::hovered_tooltip(self)
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        ConsoleRegion::set_shows_menus(self, shows_menus);
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        self.set_header_side(HeaderSide::of_placed(placed));
    }
}

impl PartRegion for InfoRegion {
    part_region_identity!();
    part_region_laid_out!(InfoRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::Info
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(InfoRegion::part_tree(self), Some(info_back())))
    }

    fn body_trees(&self) -> Vec<&PlacedTree> {
        InfoRegion::body_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        InfoRegion::header_trees(self)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        InfoRegion::hovered_tooltip(self)
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        InfoRegion::set_shows_menus(self, shows_menus);
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        self.set_header_side(HeaderSide::of_placed(placed));
    }
}
