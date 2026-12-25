use crate::layout::region_frame::RegionType;
use crate::tree::blast_radius::BlastRadius;
use crate::tree::sectioned_part_tree::{SectionReads, SectionedPartTree, SectionsLaidOut};
use crate::viewport_chrome::chrome_layout::ChromeLayout;

pub(crate) fn adopt_viewport_sections(
    tree: &mut SectionedPartTree,
    layout: &ChromeLayout,
    reads: &SectionReads,
) -> BlastRadius {
    let laid = SectionsLaidOut {
        draws: &layout.laid_out.draw.items,
        targets: &layout.laid_out.hits.targets,
        sections: &layout.sections,
    };
    let mut radius = tree.show_canvas(true);

    radius.add(tree.adopt_sections(laid, &|region: RegionType, target| reads.reads_of(region, target)));

    radius
}
