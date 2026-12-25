use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;

use crate::tree::read_keys::*;

pub const MENU_READS: [DataKey; 3] = [UNDO_HISTORY, JOBS, INTERFACE_STATE];

pub fn scene_template_reads() -> Vec<DataKey> {
    reads_of_fields(&[DataField::Scenes, DataField::ActiveScene, DataField::Name], &EDITOR_CHOICE_READS)
}

pub fn view_layer_template_reads() -> Vec<DataKey> {
    reads_of_fields(&[DataField::ViewLayers, DataField::ActiveViewLayer, DataField::Name], &EDITOR_CHOICE_READS)
}
