use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;

use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::layout::region_frame::RegionType;
use crate::tree::changed_fields::changes_stay_within;
use crate::tree::read_keys::*;

impl ImageEditorRegion {
    pub fn reads_of(&self, region: RegionType) -> Vec<DataKey> {
        match region {
            RegionType::Header | RegionType::ToolHeader | RegionType::Tools => reads_of_fields(
                &[DataField::Name, DataField::Exists, DataField::Source],
                &joined_reads(&[&TOOL_READS, &VIEW_READS]),
            ),
            _ => reads_of_fields(
                &[&IMAGE_FIELDS[..], &SELECTION_FIELDS[..]].concat(),
                &joined_reads(&[&TOOL_READS, &VIEW_READS, &[SCENE_FRAME, SCENE_SELECTION]]),
            ),
        }
    }
}

pub fn changes_patch_tool_pieces_only(changed: &[FieldKey]) -> bool {
    changes_stay_within(changed, &[DataField::ToolSettings, DataField::PaintModes])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_setting_changes_patch_only_the_tool_pieces() {
        assert!(changes_patch_tool_pieces_only(&[TOOL_SETTINGS.into(), PAINT_MODES.into()]));
    }

    #[test]
    fn an_image_or_mode_change_rebuilds_the_snapshot() {
        let image = FieldKey::whole(DataKey::of(3, DataField::Contents));

        assert!(!changes_patch_tool_pieces_only(&[TOOL_SETTINGS.into(), image]));
        assert!(!changes_patch_tool_pieces_only(&[PROJECT_MODE.into()]));
        assert!(!changes_patch_tool_pieces_only(&[]));
    }
}
