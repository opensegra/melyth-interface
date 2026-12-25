use crate::screen::area_family::AreaFamily;
use crate::screen::part_region::PartRegion;
use crate::screen::part_tree_view::PartTreeView;
use crate::top_bar::top_bar_colours::bar_back;
use crate::top_bar::top_bar_region::TopBarRegion;
use crate::tree::placed_tree::PlacedTree;
use crate::window_bars::status_bar_region::StatusBarRegion;
use crate::window_bars::workspace_sidebar_region::WorkspaceSidebarRegion;

impl PartRegion for TopBarRegion {
    part_region_identity!();
    part_region_laid_out!(TopBarRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::TopBar
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(TopBarRegion::part_tree(self), Some(bar_back())))
    }

    fn body_trees(&self) -> Vec<&PlacedTree> {
        TopBarRegion::body_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        TopBarRegion::header_trees(self)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        TopBarRegion::hovered_tooltip(self).map(str::to_owned)
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        TopBarRegion::set_shows_menus(self, shows_menus);
    }
}

impl PartRegion for WorkspaceSidebarRegion {
    part_region_identity!();
    part_region_laid_out!(WorkspaceSidebarRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::WorkspaceSidebar
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(WorkspaceSidebarRegion::part_tree(self), None))
    }

    fn body_trees(&self) -> Vec<&PlacedTree> {
        WorkspaceSidebarRegion::body_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        WorkspaceSidebarRegion::header_trees(self)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        WorkspaceSidebarRegion::hovered_tooltip(self).map(str::to_owned)
    }
}

impl PartRegion for StatusBarRegion {
    part_region_identity!();
    part_region_laid_out!(StatusBarRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::StatusBar
    }

    fn part_tree(&self) -> Option<crate::screen::part_tree_view::PartTreeView<'_>> {
        Some(crate::screen::part_tree_view::PartTreeView::of_sections(StatusBarRegion::part_tree(self), None))
    }

    fn body_trees(&self) -> Vec<&PlacedTree> {
        StatusBarRegion::body_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        StatusBarRegion::header_trees(self)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        StatusBarRegion::hovered_tooltip(self).map(str::to_owned)
    }
}
