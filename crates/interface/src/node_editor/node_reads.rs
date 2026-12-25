use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;

use crate::layout::region_frame::RegionType;
use crate::node_editor::melyth_node_editor_snapshot::NodeSnapshotPieces;
use crate::node_editor::node_editor_region::NodeEditorRegion;
use crate::tree::changed_fields::{changes_reach_any, changes_stay_within};
use crate::tree::read_keys::*;

impl NodeEditorRegion {
    pub fn reads_of(&self, region: RegionType) -> Vec<DataKey> {
        match region {
            RegionType::Header => {
                reads_of_fields(&[DataField::Materials, DataField::MaterialSlots, DataField::Name], &MODE_READS)
            }
            _ => reads_of_fields(
                &[&NODE_FIELDS[..], &SELECTION_FIELDS[..]].concat(),
                &joined_reads(&[&MODE_READS, &[SCENE_SELECTION, SCENE_FRAME, PREFERENCES]]),
            ),
        }
    }
}

const CONTEXT_FIELDS: [DataField; 3] = [DataField::Name, DataField::Selection, DataField::Active];

pub fn node_pieces_reached(changed: &[FieldKey]) -> Option<NodeSnapshotPieces> {
    let patched = [&[DataField::Contents, DataField::Frame][..], &CONTEXT_FIELDS[..]].concat();

    changes_stay_within(changed, &patched).then(|| NodeSnapshotPieces {
        header: changes_reach_any(changed, &[DataField::Contents]),
        context: changes_reach_any(changed, &CONTEXT_FIELDS),
    })
}

#[cfg(test)]
mod tests {
    use melyth_action_values::data_keys::DataKey;

    use super::*;

    fn whole(owner: u64, field: DataField) -> FieldKey {
        FieldKey::whole(DataKey::of(owner, field))
    }

    #[test]
    fn a_tree_content_change_patches_the_drawing_and_the_header() {
        let pieces = node_pieces_reached(&[whole(7, DataField::Contents)]);

        assert_eq!(pieces, Some(NodeSnapshotPieces { header: true, context: false }));
    }

    #[test]
    fn a_frame_change_patches_the_drawing_alone() {
        let pieces = node_pieces_reached(&[whole(1, DataField::Frame)]);

        assert_eq!(pieces, Some(NodeSnapshotPieces { header: false, context: false }));
    }

    #[test]
    fn a_name_selection_or_active_change_patches_the_header_references_and_context_path() {
        let context = Some(NodeSnapshotPieces { header: true, context: true });

        assert_eq!(node_pieces_reached(&[whole(7, DataField::Contents), whole(7, DataField::Name)]), context);
        assert_eq!(node_pieces_reached(&[whole(1, DataField::Selection)]).map(|pieces| pieces.context), Some(true));
        assert_eq!(node_pieces_reached(&[whole(1, DataField::Active)]).map(|pieces| pieces.context), Some(true));
    }

    #[test]
    fn any_other_change_or_none_rebuilds_the_snapshot() {
        assert_eq!(node_pieces_reached(&[whole(1, DataField::Transform)]), None);
        assert_eq!(node_pieces_reached(&[]), None);
    }
}
