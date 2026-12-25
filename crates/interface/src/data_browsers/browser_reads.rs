use melyth_action_values::data_keys::DataKey;

use crate::data_browsers::file_browser_region::FileBrowserRegion;
use crate::layout::region_frame::RegionType;
use crate::tree::read_keys::*;

impl FileBrowserRegion {
    pub fn reads_of(&self, _region: RegionType) -> Vec<DataKey> {
        reads_of_fields(&ASSET_FIELDS, &EDITOR_CHOICE_READS)
    }
}
