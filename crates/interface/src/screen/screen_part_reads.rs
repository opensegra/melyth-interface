use melyth_action_values::data_keys::DataKey;

use crate::layout::region_frame::RegionType;
use crate::screen::notice_region::NoticeRegion;
use crate::screen::preferences_area::PreferencesArea;
use crate::tree::read_keys::*;

impl NoticeRegion {
    pub fn reads_of(&self, _region: RegionType) -> Vec<DataKey> {
        EDITOR_CHOICE_READS.to_vec()
    }
}

impl PreferencesArea {
    pub fn reads_of(&self, _region: RegionType) -> Vec<DataKey> {
        PREFERENCES_READS.to_vec()
    }
}
