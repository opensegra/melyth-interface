use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;

use crate::layout::region_frame::RegionType;
use crate::region::properties_editor::PropertiesEditor;
use crate::tree::read_keys::*;

pub const PROPERTIES_STRUCTURE_FIELDS: [DataField; 45] = [
    DataField::GltfExport,
    DataField::Exists,
    DataField::Name,
    DataField::Contents,
    DataField::Selection,
    DataField::Active,
    DataField::Parent,
    DataField::ObjectData,
    DataField::Mesh,
    DataField::Shape,
    DataField::VertexMasks,
    DataField::Modifiers,
    DataField::Constraints,
    DataField::Pose,
    DataField::Skeleton,
    DataField::Physics,
    DataField::MaterialSlots,
    DataField::Materials,
    DataField::ShaderEffects,
    DataField::ParticleSettings,
    DataField::Collections,
    DataField::Exporters,
    DataField::Importer,
    DataField::Objects,
    DataField::Mode,
    DataField::ToolSettings,
    DataField::PaintModes,
    DataField::Scenes,
    DataField::ActiveScene,
    DataField::ViewLayers,
    DataField::ActiveViewLayer,
    DataField::ActiveCollection,
    DataField::CollectionSelection,
    DataField::World,
    DataField::RigidBodyWorld,
    DataField::Render,
    DataField::RenderSettings,
    DataField::SequenceEditor,
    DataField::CompositingNodes,
    DataField::TextureNodeGroups,
    DataField::Preview,
    DataField::Libraries,
    DataField::Asset,
    DataField::CustomProperties,
    DataField::Timing,
];

pub fn properties_structure_reads() -> Vec<DataKey> {
    reads_of_fields(&PROPERTIES_STRUCTURE_FIELDS, &[ACTIVE_OBJECT, PROJECT_MODE, SCENE_SELECTION])
}

pub fn reaches_properties_structure(changed: &[FieldKey]) -> bool {
    changed.iter().any(|written| PROPERTIES_STRUCTURE_FIELDS.iter().any(|field| written.key.field == *field as u32))
}

impl PropertiesEditor {
    pub fn reads_of(&self, region: RegionType) -> Vec<DataKey> {
        match region {
            RegionType::Header => EDITOR_CHOICE_READS.to_vec(),
            RegionType::NavigationBar | RegionType::Window => properties_structure_reads(),
            _ => Vec::new(),
        }
    }
}
