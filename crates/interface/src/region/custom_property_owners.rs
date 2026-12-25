use melyth_action_values::document::armature_id::ArmatureId;
use melyth_action_values::document::camera_id::CameraId;
use melyth_action_values::document::curve_id::CurveId;
use melyth_action_values::document::grease_pencil_id::GreasePencilId;
use melyth_action_values::document::hair_curves_id::HairCurvesId;
use melyth_action_values::document::lattice_id::LatticeId;
use melyth_action_values::document::light_id::LightId;
use melyth_action_values::document::material_id::MaterialId;
use melyth_action_values::document::mesh_id::MeshId;
use melyth_action_values::document::metaball_id::MetaballId;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::point_cloud_id::PointCloudId;
use melyth_action_values::document::property_owner_part_record::PropertyOwner;
use melyth_action_values::document::scene_id::SceneId;
use melyth_action_values::document::speaker_id::SpeakerId;
use melyth_action_values::document::texture_id::TextureId;
use melyth_action_values::document::volume_id::VolumeId;
use melyth_action_values::document::workspace_id::WorkspaceId;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::drivers::action::ActionId;
use melyth_action_values::rigging::light::probe_id::LightProbeId;
use melyth_action_values::rigging::node_tree::id::NodeTreeId;
use melyth_action_values::rigging::object::kind::ObjectKind;
use melyth_action_values::rigging::world_id::WorldId;
use melyth_action_values::sequencer::strip::id::StripId;
use melyth_action_values::simulation::physics::particle::ParticleSettingsId;
use melyth_engine_session::object_facts::ObjectFacts;
use melyth_engine_session::scene_facts::SceneFacts;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_screen_values::workspace::workspace_shelf::WorkspaceShelf;

use crate::region::strip_tab_reading::active_strip_of;

const OBJECT_WORD: &str = "object";
const MESH_WORD: &str = "mesh";
const CAMERA_WORD: &str = "camera";
const LIGHT_WORD: &str = "light";
const CURVE_WORD: &str = "curve";
const POINT_CLOUD_WORD: &str = "point_cloud";
const LATTICE_WORD: &str = "lattice";
const METABALL_WORD: &str = "metaball";
const HAIR_CURVES_WORD: &str = "hair_curves";
const VOLUME_WORD: &str = "volume";
const MATERIAL_WORD: &str = "material";
const WORLD_WORD: &str = "world";
const TEXTURE_WORD: &str = "texture";
const LIGHT_PROBE_WORD: &str = "light_probe";
const ARMATURE_WORD: &str = "armature";
const COLLECTION_WORD: &str = "collection";
const SCENE_WORD: &str = "scene";
const GREASE_PENCIL_WORD: &str = "grease_pencil";
const SPEAKER_WORD: &str = "speaker";
const PARTICLE_SETTINGS_WORD: &str = "particle_settings";
const VIEW_LAYER_WORD: &str = "view_layer";
const BONE_WORD: &str = "bone";
const POSE_BONE_WORD: &str = "pose_bone";
const BONE_COLLECTION_WORD: &str = "bone_collection";
const STRIP_WORD: &str = "strip";
const NODE_WORD: &str = "node";
const ACTION_WORD: &str = "action";
const WORKSPACE_WORD: &str = "workspace";

pub fn owner_text(owner: PropertyOwner) -> String {
    let (word, id) = match owner {
        PropertyOwner::Object(id) => (OBJECT_WORD, id.0),
        PropertyOwner::Mesh(id) => (MESH_WORD, id.0),
        PropertyOwner::Camera(id) => (CAMERA_WORD, id.0),
        PropertyOwner::Light(id) => (LIGHT_WORD, id.0),
        PropertyOwner::Curve(id) => (CURVE_WORD, id.0),
        PropertyOwner::PointCloud(id) => (POINT_CLOUD_WORD, id.0),
        PropertyOwner::Lattice(id) => (LATTICE_WORD, id.0),
        PropertyOwner::Metaball(id) => (METABALL_WORD, id.0),
        PropertyOwner::HairCurves(id) => (HAIR_CURVES_WORD, id.0),
        PropertyOwner::Volume(id) => (VOLUME_WORD, id.0),
        PropertyOwner::Material(id) => (MATERIAL_WORD, id.0),
        PropertyOwner::World(id) => (WORLD_WORD, id.0),
        PropertyOwner::Texture(id) => (TEXTURE_WORD, id.0),
        PropertyOwner::LightProbe(id) => (LIGHT_PROBE_WORD, id.0),
        PropertyOwner::Armature(id) => (ARMATURE_WORD, id.0),
        PropertyOwner::Collection(id) => (COLLECTION_WORD, id.0),
        PropertyOwner::Scene(id) => (SCENE_WORD, id.0),
        PropertyOwner::GreasePencil(id) => (GREASE_PENCIL_WORD, id.0),
        PropertyOwner::Speaker(id) => (SPEAKER_WORD, id.0),
        PropertyOwner::ParticleSettings(id) => (PARTICLE_SETTINGS_WORD, id.0),
        PropertyOwner::ViewLayer(index) => (VIEW_LAYER_WORD, index as u64),
        PropertyOwner::Action(id) => (ACTION_WORD, id.0),
        PropertyOwner::Workspace(id) => (WORKSPACE_WORD, id.0),
        PropertyOwner::Strip { scene, strip } => return format!("{STRIP_WORD}.{}.{}", scene.0, strip.0),
        PropertyOwner::Node { tree, node } => return format!("{NODE_WORD}.{}.{node}", tree.0),
        PropertyOwner::Bone { armature, bone } => return format!("{BONE_WORD}.{}.{bone}", armature.0),
        PropertyOwner::PoseBone { part, bone } => return format!("{POSE_BONE_WORD}.{}.{bone}", part.0),
        PropertyOwner::BoneCollection { armature, collection } => {
            return format!("{BONE_COLLECTION_WORD}.{}.{collection}", armature.0);
        }
    };

    format!("{word}.{id}")
}

fn listed_owner(word: &str, id: u64, index: &str) -> Option<PropertyOwner> {
    Some(match word {
        BONE_WORD => PropertyOwner::Bone { armature: ArmatureId(id), bone: index.parse().ok()? },
        POSE_BONE_WORD => PropertyOwner::PoseBone { part: PartId(id), bone: index.parse().ok()? },
        BONE_COLLECTION_WORD => {
            PropertyOwner::BoneCollection { armature: ArmatureId(id), collection: index.parse().ok()? }
        }
        STRIP_WORD => PropertyOwner::Strip { scene: SceneId(id), strip: StripId(index.parse().ok()?) },
        NODE_WORD => PropertyOwner::Node { tree: NodeTreeId(id), node: index.parse().ok()? },
        _ => return None,
    })
}

pub fn parse_owner(text: &str) -> Option<PropertyOwner> {
    let (word, rest) = text.split_once('.')?;

    if let Some((id, index)) = rest.split_once('.') {
        return listed_owner(word, id.parse().ok()?, index);
    }

    let id: u64 = rest.parse().ok()?;

    Some(match word {
        OBJECT_WORD => PropertyOwner::Object(PartId(id)),
        MESH_WORD => PropertyOwner::Mesh(MeshId(id)),
        CAMERA_WORD => PropertyOwner::Camera(CameraId(id)),
        LIGHT_WORD => PropertyOwner::Light(LightId(id)),
        CURVE_WORD => PropertyOwner::Curve(CurveId(id)),
        POINT_CLOUD_WORD => PropertyOwner::PointCloud(PointCloudId(id)),
        LATTICE_WORD => PropertyOwner::Lattice(LatticeId(id)),
        METABALL_WORD => PropertyOwner::Metaball(MetaballId(id)),
        HAIR_CURVES_WORD => PropertyOwner::HairCurves(HairCurvesId(id)),
        VOLUME_WORD => PropertyOwner::Volume(VolumeId(id)),
        MATERIAL_WORD => PropertyOwner::Material(MaterialId(id)),
        WORLD_WORD => PropertyOwner::World(WorldId(id)),
        TEXTURE_WORD => PropertyOwner::Texture(TextureId(id)),
        LIGHT_PROBE_WORD => PropertyOwner::LightProbe(LightProbeId(id)),
        ARMATURE_WORD => PropertyOwner::Armature(ArmatureId(id)),
        COLLECTION_WORD => PropertyOwner::Collection(CollectionId(id)),
        SCENE_WORD => PropertyOwner::Scene(SceneId(id)),
        GREASE_PENCIL_WORD => PropertyOwner::GreasePencil(GreasePencilId(id)),
        SPEAKER_WORD => PropertyOwner::Speaker(SpeakerId(id)),
        PARTICLE_SETTINGS_WORD => PropertyOwner::ParticleSettings(ParticleSettingsId(id)),
        VIEW_LAYER_WORD => PropertyOwner::ViewLayer(usize::try_from(id).ok()?),
        ACTION_WORD => PropertyOwner::Action(ActionId(id)),
        WORKSPACE_WORD => PropertyOwner::Workspace(WorkspaceId(id)),
        _ => return None,
    })
}

fn object_data_owner(object: &ObjectFacts) -> Option<PropertyOwner> {
    Some(match object.kind {
        ObjectKind::Camera { data: id } => PropertyOwner::Camera(id),
        ObjectKind::Light { data: id } => PropertyOwner::Light(id),
        ObjectKind::Text { data: id } | ObjectKind::Curve { data: id } | ObjectKind::Surface { data: id } => {
            PropertyOwner::Curve(id)
        }
        ObjectKind::PointCloud { data: id } => PropertyOwner::PointCloud(id),
        ObjectKind::Lattice { data: id } => PropertyOwner::Lattice(id),
        ObjectKind::Metaball { data: id } => PropertyOwner::Metaball(id),
        ObjectKind::HairCurves { data: id } => PropertyOwner::HairCurves(id),
        ObjectKind::Volume { data: id } => PropertyOwner::Volume(id),
        ObjectKind::Armature { data: id } => PropertyOwner::Armature(id),
        ObjectKind::LightProbe { data: id, .. } => PropertyOwner::LightProbe(id),
        ObjectKind::GreasePencil { data: id } => PropertyOwner::GreasePencil(id),
        ObjectKind::Speaker { data: id } => PropertyOwner::Speaker(id),
        ObjectKind::Mesh => PropertyOwner::Mesh(object.mesh?),
        ObjectKind::Empty { .. } => return None,
    })
}

fn armature_owners(engine: &dyn SnapshotReads, part: PartId) -> Vec<(&'static str, PropertyOwner)> {
    let Some(armature) = engine.armature_of(part) else { return Vec::new() };

    let bones = armature.active_bone.into_iter().flat_map(|bone| {
        let owned = PropertyOwner::Bone { armature: armature.id, bone };

        [("active_bone", owned), ("edit_bone", owned), ("active_pose_bone", PropertyOwner::PoseBone { part, bone })]
    });
    let collection = armature.active_collection.map(|collection| {
        ("armature.collections.active", PropertyOwner::BoneCollection { armature: armature.id, collection })
    });

    bones.chain(collection).collect()
}

pub fn shown_property_owners(
    engine: &dyn SnapshotReads,
    (part, object): (Option<PartId>, Option<&ObjectFacts>),
    scene: Option<&SceneFacts>,
    texture: Option<u64>,
) -> Vec<(&'static str, PropertyOwner)> {
    let mut owners = Vec::new();

    if let Some(part) = part {
        owners.push(("object", PropertyOwner::Object(part)));
        owners.extend(
            engine.active_particle_settings(part).map(|id| ("particle_settings", PropertyOwner::ParticleSettings(id))),
        );
        owners.extend(armature_owners(engine, part));
    }

    if let Some(object) = object {
        owners.extend(object_data_owner(object).map(|owner| ("object.data", owner)));
        owners.extend(
            object.active_material.as_ref().map(|row| ("material", PropertyOwner::Material(MaterialId(row.id)))),
        );
    }

    if let Some(scene) = scene {
        owners.push(("scene", PropertyOwner::Scene(SceneId(scene.id))));
        owners.extend(scene.world.as_ref().map(|row| ("world", PropertyOwner::World(WorldId(row.id)))));
        owners.extend(scene.view_layers.active.map(|index| ("view_layer", PropertyOwner::ViewLayer(index))));
        owners.extend(
            active_strip_of(engine)
                .map(|strip| ("active_strip", PropertyOwner::Strip { scene: SceneId(scene.id), strip: strip.id })),
        );
    }

    owners.extend(texture.map(|id| ("texture", PropertyOwner::Texture(TextureId(id)))));
    owners.extend(engine.active_collection().map(|id| ("collection", PropertyOwner::Collection(id))));
    owners.extend(
        WorkspaceShelf::active_id(engine.workspace_pins())
            .map(|entered| ("workspace", PropertyOwner::Workspace(WorkspaceId::of_identifier(&entered)))),
    );

    owners
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_owner_reads_back_from_its_text() {
        let owners = [
            PropertyOwner::Object(PartId(3)),
            PropertyOwner::Mesh(MeshId(4)),
            PropertyOwner::World(WorldId(1)),
            PropertyOwner::Texture(TextureId(9)),
            PropertyOwner::ViewLayer(0),
            PropertyOwner::Bone { armature: ArmatureId(2), bone: 7 },
            PropertyOwner::PoseBone { part: PartId(5), bone: 7 },
            PropertyOwner::BoneCollection { armature: ArmatureId(2), collection: 1 },
            PropertyOwner::Strip { scene: SceneId(1), strip: StripId(6) },
            PropertyOwner::Node { tree: NodeTreeId(3), node: 12 },
            PropertyOwner::Action(ActionId(8)),
            PropertyOwner::Workspace(WorkspaceId(77)),
        ];

        for owner in owners {
            assert_eq!(parse_owner(&owner_text(owner)), Some(owner));
        }

        assert_eq!(parse_owner("mesh"), None);
        assert_eq!(parse_owner("mesh.4.2"), None);
        assert_eq!(parse_owner("window.1"), None);
    }
}
