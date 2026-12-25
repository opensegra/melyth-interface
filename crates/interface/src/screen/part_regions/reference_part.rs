use crate::layout::header_side::HeaderSide;
use crate::layout::region_frame::PlacedRegion;
use crate::reference_editor::reference_editor_region::ReferenceEditorRegion;
use crate::screen::area_family::AreaFamily;
use crate::screen::part_region::PartRegion;
use crate::tree::kept_region::KeptRegion;
use crate::tree::placed_tree::PlacedTree;

impl PartRegion for ReferenceEditorRegion {
    part_region_identity!();
    part_region_laid_out!(ReferenceEditorRegion);

    fn family(&self) -> AreaFamily {
        AreaFamily::Reference
    }

    fn panel_trees(&self) -> Vec<&KeptRegion> {
        ReferenceEditorRegion::panel_trees(self)
    }

    fn body_trees(&self) -> Vec<&PlacedTree> {
        ReferenceEditorRegion::body_trees(self)
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        ReferenceEditorRegion::header_trees(self)
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        self.set_header_side(HeaderSide::of_placed(placed));
    }

    fn hovered_tooltip(&self) -> Option<String> {
        ReferenceEditorRegion::hovered_tooltip(self).map(str::to_owned)
    }
}
