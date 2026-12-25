use melyth_action_values::data_keys::DataKey;

use crate::layout::region_frame::RegionType;
use crate::outliner::outliner_region::OutlinerRegion;
use crate::tree::read_keys::*;

impl OutlinerRegion {
    pub fn reads_of(&self, region: RegionType) -> Vec<DataKey> {
        match region {
            RegionType::Header => joined_reads(&[&EDITOR_CHOICE_READS, &[ACTIVE_OBJECT, SCENE_SELECTION]]),
            _ => reads_of_fields(&OUTLINER_FIELDS, &EDITOR_CHOICE_READS),
        }
    }
}
