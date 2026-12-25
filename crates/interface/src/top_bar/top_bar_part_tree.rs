use melyth_action_values::data_keys::DataKey;

use crate::layout::laid_out_region::LaidOutRegion;
use crate::tree::section_cuts::DrawnSection;
use crate::tree::sectioned_part_tree::{SectionReads, SectionedPartTree, SectionsLaidOut};
use crate::tree::shown_reads::ShownReads;
use crate::tree::widget_reads::WidgetReads;

pub(super) fn adopt_top_bar_sections<'reads>(
    part_tree: &mut SectionedPartTree,
    laid: &LaidOutRegion,
    (sections, shown): (&[DrawnSection], &ShownReads),
    widgets: impl Iterator<Item = &'reads WidgetReads>,
    region_reads: &[DataKey],
) {
    let reads = SectionReads::of(widgets, &|_| region_reads.to_vec());
    let laid = SectionsLaidOut { draws: &laid.draw.items, targets: &laid.hits.targets, sections };

    part_tree.adopt_shown_sections(laid, &|region, target| reads.reads_of(region, target), shown);
}
