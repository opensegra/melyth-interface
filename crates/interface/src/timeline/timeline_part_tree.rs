use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::leaf_paint_context::LeafPaintContext;
use crate::tree::blast_radius::BlastRadius;
use crate::tree::section_cuts::DrawnSection;
use crate::tree::sectioned_part_tree::{SectionReads, SectionedPartTree, SectionsLaidOut};
use melyth_action_values::data_keys::key_field::FieldKey;

pub(super) fn adopt_timeline_sections(
    part_tree: &mut SectionedPartTree,
    laid: &LaidOutRegion,
    sections: &[DrawnSection],
    reads: &SectionReads,
) {
    let laid = SectionsLaidOut { draws: &laid.draw.items, targets: &laid.hits.targets, sections };

    part_tree.adopt_sections(laid, &|region, target| reads.reads_of(region, target));
}

pub(super) fn adopt_timeline_changes(
    part_tree: &mut SectionedPartTree,
    changed: &[FieldKey],
    laid: &LaidOutRegion,
    sections: &[DrawnSection],
    reads: &SectionReads,
    context: &mut LeafPaintContext<'_>,
) -> Option<BlastRadius> {
    let laid = SectionsLaidOut { draws: &laid.draw.items, targets: &laid.hits.targets, sections };

    part_tree.adopt_for_changes(changed, laid, &|region, target| reads.reads_of(region, target), context)
}
