use std::sync::Arc;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;

use crate::layout::region_frame::RegionType;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionReads {
    by_region: Arc<[(RegionType, Vec<FieldKey>)]>,
}

impl RegionReads {
    pub fn of(region_reads: &dyn Fn(RegionType) -> Vec<DataKey>) -> RegionReads {
        let by_region = RegionType::ALL
            .iter()
            .map(|region| (*region, region_reads(*region).into_iter().map(FieldKey::whole).collect()))
            .collect();

        RegionReads { by_region }
    }

    pub fn reads_of(&self, region: RegionType) -> &[FieldKey] {
        self.by_region.iter().find(|(held, _)| *held == region).map_or(&[], |(_, reads)| reads.as_slice())
    }
}
