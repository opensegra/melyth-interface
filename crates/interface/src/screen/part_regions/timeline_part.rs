use crate::animation_editors::animation_snapshot::FrameRange;
use crate::layout::header_side::HeaderSide;
use crate::layout::region_frame::PlacedRegion;
use crate::screen::area_family::AreaFamily;
use crate::screen::part_region::PartRegion;
use crate::screen::part_tree_view::PartTreeView;
use crate::timeline::timeline_colours::frame_area_back;
use crate::timeline::timeline_region::TimelineRegion;
use crate::tree::placed_tree::PlacedTree;

impl PartRegion for TimelineRegion {
    part_region_identity!();
    part_region_laid_out!(TimelineRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::Timeline
    }

    fn draws_region_frames(&self) -> bool {
        true
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(TimelineRegion::part_tree(self), Some(frame_area_back())))
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        TimelineRegion::header_trees(self)
    }

    fn shared_frames(&self) -> Option<FrameRange> {
        TimelineRegion::shared_frames(self)
    }

    fn adopt_shared_frames(&mut self, frames: FrameRange) {
        TimelineRegion::adopt_shared_frames(self, frames);
    }

    fn visible_frames(&self) -> Option<FrameRange> {
        Some(self.view_range())
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        TimelineRegion::set_shows_menus(self, shows_menus);
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        self.set_header_side(HeaderSide::of_placed(placed));
    }
}
