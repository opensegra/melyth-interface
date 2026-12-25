use std::borrow::Cow;

use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_action_values::operator_connection::OperatorId;

use crate::hit_path::hit_list::{HitAction, HitTarget};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::tree::read_keys::{JOBS, PREFERENCES_READS};
use crate::tree::section_cuts::SectionCuts;
use crate::tree::sectioned_part_tree::{SectionedPartTree, SectionsLaidOut};
use crate::tree::shown_reads::ShownReads;

pub(super) fn adopt_status_bar_section(tree: &mut SectionedPartTree, laid: &LaidOutRegion, shown: &ShownReads) {
    let draws = &laid.draw.items;
    let targets = &laid.hits.targets;
    let mut cuts = SectionCuts::default();

    cuts.cut(RegionType::Header, draws.len(), targets.len());

    let sections = cuts.into_sections();

    let laid = SectionsLaidOut { draws, targets, sections: &sections };

    tree.adopt_shown_sections(laid, &|_, target| Cow::Owned(reads_of(target)), shown);
}

fn reads_of(target: &HitTarget) -> Vec<FieldKey> {
    match &target.action {
        HitAction::RunOperator { operation: PressedOperation::CancelJob { .. } } => vec![FieldKey::whole(JOBS)],
        HitAction::RunOperator {
            operation:
                PressedOperation::Operator {
                    operator:
                        OperatorId::EXTENSIONS_USERPREF_SHOW_FOR_UPDATE | OperatorId::EXTENSIONS_USERPREF_SHOW_ONLINE,
                    ..
                },
        } => PREFERENCES_READS.into_iter().map(FieldKey::whole).collect(),
        _ => Vec::new(),
    }
}
