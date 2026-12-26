use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;

use std::sync::OnceLock;

use crate::layout::region_frame::RegionType;
use crate::tree::read_keys::*;
use crate::tree::region_reads::RegionReads;

const L16_TOOL_FIELDS: [DataField; 9] = [
    DataField::Transform,
    DataField::World,
    DataField::Pose,
    DataField::Selection,
    DataField::Contents,
    DataField::Mesh,
    DataField::Source,
    DataField::PointPositions,
    DataField::GarmentPattern,
];

pub fn viewport_region_reads() -> RegionReads {
    static PREPARED: OnceLock<RegionReads> = OnceLock::new();

    PREPARED.get_or_init(|| RegionReads::of(&viewport_reads_of)).clone()
}

pub fn viewport_reads_of(region: RegionType) -> Vec<DataKey> {
    match region {
        RegionType::Header => joined_reads(&[&MODE_READS, &VIEW_READS, &[SCENE_SELECTION]]),
        RegionType::ToolHeader | RegionType::Tools => TOOL_READS.to_vec(),
        RegionType::Ui => reads_of_fields(
            &[
                &OBJECT_FIELDS[..],
                &GEOMETRY_FIELDS[..],
                &[DataField::Units, DataField::SceneCamera, DataField::GltfExport][..],
            ]
            .concat(),
            &joined_reads(&[&MODE_READS, &VIEW_READS, &[SCENE_SELECTION, SCENE_FRAME]]),
        ),
        RegionType::Hud => reads_of_fields(&L16_TOOL_FIELDS, &[UNDO_HISTORY, INTERFACE_STATE]),
        RegionType::AssetShelf | RegionType::AssetShelfHeader => reads_of_fields(&ASSET_FIELDS, &TOOL_READS),
        _ => reads_of_fields(
            &OBJECT_FIELDS,
            &joined_reads(&[&MODE_READS, &VIEW_READS, &[UNDO_HISTORY, SCENE_SELECTION]]),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hud_reads_lamp_and_world_fields_so_the_two_suns_warning_follows_them() {
        let reads = viewport_reads_of(RegionType::Hud);

        assert!(reads.contains(&any_owner(DataField::World)));
        assert!(reads.contains(&any_owner(DataField::Transform)));
        assert!(reads.contains(&INTERFACE_STATE));

        for field in [DataField::Source, DataField::PointPositions, DataField::GarmentPattern, DataField::Contents] {
            assert!(reads.contains(&any_owner(field)));
        }
    }
}
