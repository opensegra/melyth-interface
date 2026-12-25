use crate::data_browsers::browser_colours::region_back;
use crate::data_browsers::file_browser_region::FileBrowserRegion;
use crate::data_browsers::file_browser_snapshot::BrowserKind;
use crate::data_browsers::spreadsheet_region::SpreadsheetRegion;
use crate::layout::header_side::HeaderSide;
use crate::layout::region_frame::{PlacedRegion, RegionAlignment, RegionType};
use crate::screen::area_family::AreaFamily;
use crate::screen::part_region::PartRegion;
use crate::screen::part_tree_view::PartTreeView;
use crate::tree::placed_tree::PlacedTree;

impl PartRegion for SpreadsheetRegion {
    part_region_identity!();
    part_region_laid_out!(SpreadsheetRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::Spreadsheet
    }

    fn draws_region_frames(&self) -> bool {
        true
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(SpreadsheetRegion::part_tree(self), Some(region_back())))
    }

    fn body_trees(&self) -> Vec<&PlacedTree> {
        SpreadsheetRegion::body_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        SpreadsheetRegion::header_trees(self)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        SpreadsheetRegion::hovered_tooltip(self).map(str::to_owned)
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        SpreadsheetRegion::set_shows_menus(self, shows_menus);
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        let footer_on_top =
            placed.iter().any(|shown| shown.region == RegionType::Footer && shown.alignment == RegionAlignment::Top);

        self.set_region_sides(HeaderSide::of_placed(placed), footer_on_top);
    }
}

impl PartRegion for FileBrowserRegion {
    part_region_identity!();
    part_region_laid_out!(FileBrowserRegion);

    fn family(&self) -> AreaFamily {
        match self.kind() {
            BrowserKind::Assets => AreaFamily::AssetBrowser,
            BrowserKind::Files => AreaFamily::FileBrowser,
        }
    }

    fn draws_region_frames(&self) -> bool {
        true
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        self.adopt_options_region(placed);
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(FileBrowserRegion::part_tree(self), Some(region_back())))
    }

    fn body_trees(&self) -> Vec<&PlacedTree> {
        FileBrowserRegion::body_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        FileBrowserRegion::header_trees(self)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        FileBrowserRegion::hovered_tooltip(self).map(str::to_owned)
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        FileBrowserRegion::set_shows_menus(self, shows_menus);
    }
}
