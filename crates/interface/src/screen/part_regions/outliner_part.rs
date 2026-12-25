use crate::layout::header_side::HeaderSide;
use crate::layout::region_frame::PlacedRegion;
use crate::outliner::outliner_colours::background;
use crate::outliner::outliner_region::OutlinerRegion;
use crate::screen::area_family::AreaFamily;
use crate::screen::part_region::PartRegion;
use crate::screen::part_tree_view::PartTreeView;
use crate::tree::placed_tree::PlacedTree;

impl PartRegion for OutlinerRegion {
    part_region_identity!();
    part_region_laid_out!(OutlinerRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::Outliner
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(OutlinerRegion::part_tree(self), Some(background())))
    }

    fn body_trees(&self) -> Vec<&PlacedTree> {
        OutlinerRegion::body_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        OutlinerRegion::header_trees(self)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        OutlinerRegion::hovered_tooltip(self).map(str::to_owned)
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        OutlinerRegion::set_shows_menus(self, shows_menus);
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        self.set_header_side(HeaderSide::of_placed(placed));
    }
}
