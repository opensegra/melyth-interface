use crate::animation_editors::animation_editors_region::AnimationEditorsRegion;
use crate::animation_editors::animation_snapshot::FrameRange;
use crate::animation_editors::editor_colours::canvas_back;
use crate::hit_path::region_event::RegionReply;
use crate::layout::header_side::HeaderSide;
use crate::layout::region_frame::{PlacedRegion, RegionAlignment, RegionType};
use crate::screen::area_family::AreaFamily;
use crate::screen::part_region::{PartRegion, is_region_placed};
use crate::screen::part_tree_view::PartTreeView;
use crate::tree::kept_region::KeptRegion;
use crate::tree::placed_tree::PlacedTree;

fn footer_side_of(placed: &[PlacedRegion]) -> Option<HeaderSide> {
    let footer = placed.iter().find(|shown| shown.region == RegionType::Footer && shown.rect.is_some())?;

    Some(match footer.alignment == RegionAlignment::Top {
        true => HeaderSide::Top,
        false => HeaderSide::Bottom,
    })
}

impl PartRegion for AnimationEditorsRegion {
    part_region_identity!();
    part_region_laid_out!(AnimationEditorsRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::Animation(self.editor())
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(AnimationEditorsRegion::part_tree(self), Some(canvas_back(self.editor()))))
    }

    fn panel_trees(&self) -> Vec<&KeptRegion> {
        AnimationEditorsRegion::panel_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        AnimationEditorsRegion::header_trees(self)
    }

    fn sidebar_shown(&self) -> Option<bool> {
        Some(AnimationEditorsRegion::sidebar_shown(self))
    }

    fn toggle_sidebar(&mut self) -> bool {
        let shown = AnimationEditorsRegion::sidebar_shown(self);

        self.set_sidebar_shown(!shown);

        true
    }

    fn draws_region_frames(&self) -> bool {
        true
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        let shows_sidebar = is_region_placed(placed, RegionType::Ui);

        self.set_header_side(HeaderSide::of_placed(placed));
        self.set_footer_side(footer_side_of(placed));

        if AnimationEditorsRegion::sidebar_shown(self) != shows_sidebar {
            self.set_sidebar_shown(shows_sidebar);
        }
    }

    fn panel_order(&self) -> &[String] {
        AnimationEditorsRegion::panel_order(self)
    }

    fn restore_panel_order(&mut self, order: Vec<String>) {
        AnimationEditorsRegion::restore_panel_order(self, order)
    }

    fn advance_time(&mut self, elapsed_seconds: f32) -> RegionReply {
        let flying = AnimationEditorsRegion::advance_time(self, elapsed_seconds);

        RegionReply { redraw: flying, ..RegionReply::default() }
    }

    fn hovered_tooltip(&self) -> Option<String> {
        AnimationEditorsRegion::hovered_tooltip(self).map(str::to_owned)
    }

    fn shared_frames(&self) -> Option<FrameRange> {
        AnimationEditorsRegion::shared_frames(self)
    }

    fn adopt_shared_frames(&mut self, frames: FrameRange) {
        AnimationEditorsRegion::adopt_shared_frames(self, frames);
    }

    fn visible_frames(&self) -> Option<FrameRange> {
        AnimationEditorsRegion::visible_frames(self)
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        AnimationEditorsRegion::set_shows_menus(self, shows_menus);
    }
}
