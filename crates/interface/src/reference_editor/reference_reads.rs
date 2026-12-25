use melyth_action_values::data_keys::DataKey;

use crate::layout::region_frame::RegionType;
use crate::reference_editor::reference_editor_region::ReferenceEditorRegion;
use crate::tree::read_keys::*;

impl ReferenceEditorRegion {
    pub fn reads_of(&self, _region: RegionType) -> Vec<DataKey> {
        reads_of_fields(&[&REFERENCE_FIELDS[..], &SELECTION_FIELDS[..]].concat(), &[ACTIVE_OBJECT, INTERFACE_STATE])
    }
}
