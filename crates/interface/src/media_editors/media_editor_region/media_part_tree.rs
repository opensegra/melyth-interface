use crate::tree::section_cuts::DrawnSection;
use crate::tree::sectioned_part_tree::{SectionReads, SectionedPartTree, SectionsLaidOut};

use super::MediaEditorRegion;

impl MediaEditorRegion {
    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub(super) fn adopt_part_tree(&mut self, sections: &[DrawnSection]) {
        let placed = self
            .header_trees()
            .into_iter()
            .chain(self.body_trees())
            .flat_map(|tree| tree.widget_reads())
            .chain(self.sidebar.widget_reads())
            .chain(self.tool_panels.widget_reads())
            .chain(self.footer.strip.tree().widget_reads());
        let reads = SectionReads::of(placed, &|region| self.reads_of(region));
        let laid = SectionsLaidOut { draws: &self.laid_out.draw.items, targets: &self.laid_out.hits.targets, sections };

        self.part_tree.show_canvas(true);
        self.part_tree.adopt_sections(laid, &|region, target| reads.reads_of(region, target));
    }
}
