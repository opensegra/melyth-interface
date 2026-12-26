use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::region_event::RegionReply;
use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::layout::header_side::HeaderSide;
use crate::layout::region_frame::{PlacedRegion, RegionType};
use crate::screen::area_family::AreaFamily;
use crate::screen::docked_shelf::DockedShelf;
use crate::screen::part_region::PartRegion;
use crate::screen::part_tree_view::PartTreeView;
use crate::tree::kept_region::KeptRegion;
use crate::tree::placed_tree::PlacedTree;

impl PartRegion for ImageEditorRegion {
    part_region_identity!();
    part_region_laid_out!(ImageEditorRegion);

    fn family(&self) -> AreaFamily {
        match self.is_uv_editor {
            true => AreaFamily::Uv,
            false => AreaFamily::Image,
        }
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(ImageEditorRegion::part_tree(self), None))
    }

    fn sidebar_shown(&self) -> Option<bool> {
        Some(self.settings.shows_sidebar)
    }

    fn toggle_sidebar(&mut self) -> bool {
        self.settings.shows_sidebar = !self.settings.shows_sidebar;
        self.forget_layout();

        true
    }

    fn draws_region_frames(&self) -> bool {
        true
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        let is_shown = |region: RegionType| placed.iter().any(|frame| frame.region == region && frame.rect.is_some());
        let tool_header = is_shown(RegionType::ToolHeader);
        let toolbar = is_shown(RegionType::Tools);
        let sidebar = is_shown(RegionType::Ui);
        let header_side = HeaderSide::of_placed(placed);

        if self.settings.shows_tool_settings != tool_header
            || self.settings.shows_toolbar != toolbar
            || self.settings.shows_sidebar != sidebar
            || self.settings.header_side != header_side
        {
            self.settings.header_side = header_side;
            self.settings.shows_tool_settings = tool_header;
            self.settings.shows_toolbar = toolbar;
            self.settings.shows_sidebar = sidebar;
            self.forget_layout();
        }
    }

    fn panel_trees(&self) -> Vec<&KeptRegion> {
        ImageEditorRegion::panel_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        ImageEditorRegion::header_trees(self)
    }

    fn docked_shelf(&self) -> Option<DockedShelf> {
        ImageEditorRegion::shows_paint_shelf(self).then_some(DockedShelf::Scene)
    }

    fn passes_through(&self) -> bool {
        self.edits_masks()
    }

    fn takes_pointer_at(&self, point: RegionPoint) -> bool {
        !self.leaves_press_at(point)
    }

    fn wants_frames(&self) -> bool {
        ImageEditorRegion::wants_frames(self)
    }

    fn advance_time(&mut self, elapsed_seconds: f32) -> RegionReply {
        ImageEditorRegion::advance_time(self, elapsed_seconds)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        ImageEditorRegion::hovered_tooltip(self).map(str::to_owned)
    }

    fn holds_dialog(&self) -> bool {
        ImageEditorRegion::holds_dialog(self)
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        ImageEditorRegion::set_shows_menus(self, shows_menus);
    }
}
