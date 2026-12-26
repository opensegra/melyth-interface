use melyth_action_values::data_keys::DataKey;

use crate::layout::region_frame::RegionType;
use crate::timeline::timeline_region::TimelineRegion;
use crate::tree::read_keys::*;

impl TimelineRegion {
    pub fn reads_of(&self, region: RegionType) -> Vec<DataKey> {
        match region {
            RegionType::Header => joined_reads(&[&FRAME_READS, &[TOOL_SETTINGS, ACTIVE_OBJECT, SCENE_SELECTION]]),
            _ => reads_of_fields(
                &[&ANIMATION_FIELDS[..], &SELECTION_FIELDS[..]].concat(),
                &joined_reads(&[&FRAME_READS, &[ACTIVE_OBJECT, SCENE_SELECTION, TOOL_SETTINGS, ACTIVE_WORKSPACE]]),
            ),
        }
    }
}
