use crate::layout::laid_out_region::LaidOutRegion;
use crate::tree::section_cuts::DrawnSection;
use crate::tree::sectioned_part_tree::{SectionReads, SectionedPartTree, SectionsLaidOut};

pub(super) fn adopt_image_sections(
    part_tree: &mut SectionedPartTree,
    laid: &LaidOutRegion,
    sections: &[DrawnSection],
    reads: &SectionReads,
) {
    let laid = SectionsLaidOut { draws: &laid.draw.items, targets: &laid.hits.targets, sections };

    part_tree.show_canvas(true);
    part_tree.adopt_sections(laid, &|region, target| reads.reads_of(region, target));
}
