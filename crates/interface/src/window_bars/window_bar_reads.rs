use melyth_action_values::data_keys::DataKey;

use crate::layout::region_frame::RegionType;
use crate::tree::read_keys::*;
use crate::window_bars::status_bar_region::StatusBarRegion;
use crate::window_bars::status_bar_shown_reads::STATISTICS_FIELDS;
use crate::window_bars::workspace_sidebar_region::WorkspaceSidebarRegion;

impl StatusBarRegion {
    pub fn reads_of(&self, _region: RegionType) -> Vec<DataKey> {
        reads_of_fields(
            &STATISTICS_FIELDS,
            &joined_reads(&[
                &LOG_READS,
                &PREFERENCES_READS,
                &[SCENE_SELECTION, ACTIVE_OBJECT, PROJECT_MODE, SCENE_TIMING],
            ]),
        )
    }
}

impl WorkspaceSidebarRegion {
    pub fn reads_of(&self, _region: RegionType) -> Vec<DataKey> {
        WORKSPACE_READS.to_vec()
    }
}
