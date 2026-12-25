use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;

use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::tree::read_keys::{
    GEOMETRY_FIELDS, MODE_READS, SCENE_FRAME, SCENE_SELECTION, SELECTION_FIELDS, joined_reads, reads_of_fields,
};
use crate::tree::section_cuts::SectionCuts;
use crate::tree::sectioned_part_tree::{SectionReads, SectionedPartTree, SectionsLaidOut};
use crate::tree::widget_reads::WidgetReads;

pub(super) fn adopt_spreadsheet_sections<'reads>(
    tree: &mut SectionedPartTree,
    laid: &LaidOutRegion,
    cuts: SectionCuts,
    widgets: impl Iterator<Item = &'reads WidgetReads>,
) {
    let reads = SectionReads::of(widgets, &spreadsheet_region_reads);
    let sections = cuts.into_sections();
    let laid = SectionsLaidOut { draws: &laid.draw.items, targets: &laid.hits.targets, sections: &sections };

    tree.adopt_sections(laid, &|region, target| reads.reads_of(region, target));
}

pub(super) fn spreadsheet_region_reads(region: RegionType) -> Vec<DataKey> {
    if region == RegionType::Header {
        return reads_of_fields(
            &[DataField::Exists, DataField::ObjectData],
            &joined_reads(&[&MODE_READS, &[SCENE_SELECTION]]),
        );
    }

    reads_of_fields(
        &[
            &GEOMETRY_FIELDS[..],
            &SELECTION_FIELDS[..],
            &[DataField::ObjectData, DataField::Modifiers, DataField::Contents][..],
        ]
        .concat(),
        &joined_reads(&[&MODE_READS, &[SCENE_SELECTION, SCENE_FRAME]]),
    )
}
