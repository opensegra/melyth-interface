use crate::screen::docked_shelf::DockedShelf;
use crate::layout::header_side::HeaderSide;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::layout::region_frame::{PlacedRegion, RegionType};
use crate::screen::area_family::AreaFamily;
use crate::screen::part_region::{PartRegion, is_region_placed};
use crate::screen::part_tree_view::PartTreeView;
use crate::tree::kept_region::KeptRegion;
use crate::tree::placed_tree::PlacedTree;
use crate::viewport_chrome::chrome_panels::ChromeRegionsShown;
use crate::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;

impl PartRegion for ViewportChromeRegion {
    part_region_identity!();
    part_region_laid_out!(ViewportChromeRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::Viewport
    }

    fn docked_shelf(&self) -> Option<DockedShelf> {
        Some(DockedShelf::Scene)
    }

    fn draws_scene_view(&self) -> bool {
        true
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(ViewportChromeRegion::part_tree(self), None))
    }

    fn panel_trees(&self) -> Vec<&KeptRegion> {
        ViewportChromeRegion::panel_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        ViewportChromeRegion::header_trees(self)
    }

    fn sidebar_shown(&self) -> Option<bool> {
        Some(ViewportChromeRegion::sidebar_shown(self))
    }

    fn draws_region_frames(&self) -> bool {
        true
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        let width_of = |region: RegionType| {
            placed.iter().find(|shown| shown.region == region).and_then(|shown| shown.rect).map(|rect| rect.width)
        };
        let tool_header = is_region_placed(placed, RegionType::ToolHeader);

        self.adopt_regions_shown(ChromeRegionsShown {
            tool_header,
            toolbar_width_points: width_of(RegionType::Tools),
            sidebar_width_points: width_of(RegionType::Ui),
            header_side: HeaderSide::of_placed(placed),
        });
    }

    fn panel_order(&self) -> &[String] {
        ViewportChromeRegion::panel_order(self)
    }

    fn restore_panel_order(&mut self, order: Vec<String>) {
        ViewportChromeRegion::restore_panel_order(self, order)
    }

    fn passes_through(&self) -> bool {
        ViewportChromeRegion::passes_through(self)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        ViewportChromeRegion::hovered_tooltip(self).map(str::to_owned)
    }

    fn takes_pointer_at(&self, point: RegionPoint) -> bool {
        self.owns_point(point)
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        ViewportChromeRegion::set_shows_menus(self, shows_menus);
    }
}
