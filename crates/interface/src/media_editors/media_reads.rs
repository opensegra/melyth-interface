use melyth_action_values::data_keys::DataKey;

use crate::layout::region_frame::RegionType;
use crate::media_editors::media_editor_region::MediaEditorRegion;
use crate::tree::read_keys::*;

impl MediaEditorRegion {
    pub fn reads_of(&self, _region: RegionType) -> Vec<DataKey> {
        reads_of_fields(&MEDIA_FIELDS, &joined_reads(&[&FRAME_READS, &PREFERENCES_READS]))
    }
}
