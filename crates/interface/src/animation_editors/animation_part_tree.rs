use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::tree::node_id::TreePartId;
use crate::tree::section_cuts::DrawnSection;
use crate::tree::sectioned_part_tree::{SectionReads, SectionedPartTree, SectionsLaidOut};

pub(super) fn part_id_for(editor: AnimationEditorKind) -> TreePartId {
    match editor {
        AnimationEditorKind::DopeSheet => TreePartId::DOPE_SHEET,
        AnimationEditorKind::Graph => TreePartId::GRAPH,
        AnimationEditorKind::Drivers => TreePartId::DRIVERS,
        AnimationEditorKind::NonlinearAnimation => TreePartId::NLA,
    }
}

pub(super) fn adopt_animation_sections(
    part_tree: &mut SectionedPartTree,
    laid: &LaidOutRegion,
    sections: &[DrawnSection],
    reads: &SectionReads,
) {
    let laid = SectionsLaidOut { draws: &laid.draw.items, targets: &laid.hits.targets, sections };

    part_tree.adopt_sections(laid, &|region, target| reads.reads_of(region, target));
}
