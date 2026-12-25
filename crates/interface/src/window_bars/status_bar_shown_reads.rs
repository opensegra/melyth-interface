use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;

use crate::tree::read_keys::*;

pub const STATISTICS_FIELDS: [DataField; 6] = [
    DataField::Mesh,
    DataField::ObjectData,
    DataField::Exists,
    DataField::Modifiers,
    DataField::Objects,
    DataField::PointPositions,
];

pub const STATUS_HINT_READS: [DataKey; 4] = [HINTS, PROJECT_MODE, ACTIVE_OBJECT, INTERFACE_STATE];

pub const STATUS_JOB_READS: [DataKey; 1] = [JOBS];

pub fn status_info_reads() -> Vec<DataKey> {
    reads_of_fields(
        &STATISTICS_FIELDS,
        &joined_reads(&[&PREFERENCES_READS, &[SCENE_SELECTION, ACTIVE_OBJECT, PROJECT_MODE, SCENE_TIMING]]),
    )
}
