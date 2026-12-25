use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;

use crate::layout::region_frame::RegionType;
use crate::top_bar::top_bar_region::TopBarRegion;
use crate::tree::read_keys::*;

impl TopBarRegion {
    pub fn reads_of(&self, _region: RegionType) -> Vec<DataKey> {
        reads_of_fields(
            &[
                DataField::Scenes,
                DataField::ActiveScene,
                DataField::ViewLayers,
                DataField::ActiveViewLayer,
                DataField::Name,
            ],
            &joined_reads(&[&WORKSPACE_READS, &PREFERENCES_READS, &[UNDO_HISTORY, JOBS]]),
        )
    }
}
