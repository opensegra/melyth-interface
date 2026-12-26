use melyth_action_values::data_keys::DataKey;

use crate::animation_editors::animation_editors_region::AnimationEditorsRegion;
use crate::layout::region_frame::RegionType;
use crate::tree::read_keys::*;

impl AnimationEditorsRegion {
    pub fn reads_of(&self, region: RegionType) -> Vec<DataKey> {
        match region {
            RegionType::Header => joined_reads(&[&FRAME_READS, &MODE_READS, &[SCENE_SELECTION]]),
            RegionType::Footer => joined_reads(&[&FRAME_READS, &MODE_READS, &[TOOL_SETTINGS, ACTIVE_OBJECT]]),
            _ => reads_of_fields(
                &[&ANIMATION_FIELDS[..], &SELECTION_FIELDS[..]].concat(),
                &joined_reads(&[&FRAME_READS, &[ACTIVE_OBJECT, SCENE_SELECTION, PREFERENCES, ACTIVE_WORKSPACE]]),
            ),
        }
    }
}
