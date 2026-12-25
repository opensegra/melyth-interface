use melyth_action_values::animation_core_values::animation_channels::CurveRef;
use melyth_action_values::animation_core_values::keying_set_operations::KeyingSetOperation;
use melyth_action_values::animation_core_values::keying_targets::KeyTarget;
use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::document::armature_id::ArmatureId;
use melyth_action_values::document::cache_file_id::CacheFileId;
use melyth_action_values::document::camera_id::CameraId;
use melyth_action_values::document::curve_id::CurveId;
use melyth_action_values::document::hair_curves_id::HairCurvesId;
use melyth_action_values::document::lattice_id::LatticeId;
use melyth_action_values::document::light_id::LightId;
use melyth_action_values::document::material_id::MaterialId;
use melyth_action_values::document::mesh_id::MeshId;
use melyth_action_values::document::metaball_id::MetaballId;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::point_cloud_id::PointCloudId;
use melyth_action_values::document::texture_id::TextureId;
use melyth_action_values::document::volume_id::VolumeId;
use melyth_action_values::io::export::property::{PathRoot, PropertyPath};
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_action_values::rigging::light::probe_id::LightProbeId;
use melyth_action_values::rigging::line_style::id::LineStyleId;
use melyth_action_values::rigging::world_id::WorldId;
use melyth_actions::actions_animation::AnimationAction;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

use crate::operations::property_animation::PropertyAnimation;
use crate::region::live_property_reading::parse_engine_path;

type OwnerOfId = fn(u64) -> AnimatedOwner;

const OWNERS_BY_COLLECTION: [(&str, DataBlockKind, OwnerOfId); 17] = [
    ("objects", DataBlockKind::Object, |id| AnimatedOwner::Object(PartId(id))),
    ("meshes", DataBlockKind::Mesh, |id| AnimatedOwner::Mesh(MeshId(id))),
    ("cameras", DataBlockKind::Camera, |id| AnimatedOwner::Camera(CameraId(id))),
    ("lights", DataBlockKind::Light, |id| AnimatedOwner::Light(LightId(id))),
    ("curves", DataBlockKind::Curve, |id| AnimatedOwner::Curve(CurveId(id))),
    ("lattices", DataBlockKind::Lattice, |id| AnimatedOwner::Lattice(LatticeId(id))),
    ("hair_curves", DataBlockKind::HairCurves, |id| AnimatedOwner::HairCurves(HairCurvesId(id))),
    ("metaballs", DataBlockKind::Metaball, |id| AnimatedOwner::Metaball(MetaballId(id))),
    ("volumes", DataBlockKind::Volume, |id| AnimatedOwner::Volume(VolumeId(id))),
    ("pointclouds", DataBlockKind::PointCloud, |id| AnimatedOwner::PointCloud(PointCloudId(id))),
    ("armatures", DataBlockKind::Armature, |id| AnimatedOwner::Armature(ArmatureId(id))),
    ("materials", DataBlockKind::Material, |id| AnimatedOwner::Material(MaterialId(id))),
    ("lightprobes", DataBlockKind::LightProbe, |id| AnimatedOwner::LightProbe(LightProbeId(id))),
    ("cache_files", DataBlockKind::CacheFile, |id| AnimatedOwner::CacheFile(CacheFileId(id))),
    ("worlds", DataBlockKind::World, |id| AnimatedOwner::World(WorldId(id))),
    ("textures", DataBlockKind::Texture, |id| AnimatedOwner::Texture(TextureId(id))),
    ("linestyles", DataBlockKind::LineStyle, |id| AnimatedOwner::LineStyle(LineStyleId(id))),
];

const SHAPE_KEYS_COLLECTION: &str = "shape_keys";
const SHAPE_KEY_OWNERS: [(DataBlockKind, OwnerOfId); 3] = [
    (DataBlockKind::Mesh, |id| AnimatedOwner::ShapeKeys(MeshId(id))),
    (DataBlockKind::Curve, |id| AnimatedOwner::CurveShapeKeys(CurveId(id))),
    (DataBlockKind::Lattice, |id| AnimatedOwner::LatticeShapeKeys(LatticeId(id))),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurveSpan {
    pub frames: [f32; 2],
    pub values: [f32; 2],
}

fn owner_of(engine: &EngineSnapshot, root: &PathRoot) -> Option<AnimatedOwner> {
    let PathRoot::DataBlock { collection, name } = root else {
        return engine.active_scene_id().map(AnimatedOwner::Scene);
    };

    if collection == SHAPE_KEYS_COLLECTION {
        return SHAPE_KEY_OWNERS
            .iter()
            .filter_map(|(kind, owner_of_id)| engine.data_block_id(*kind, name).map(owner_of_id))
            .find(|owner| engine.animation_data(*owner).is_some());
    }

    let (_, kind, owner_of_id) = OWNERS_BY_COLLECTION.iter().find(|(listed, ..)| listed == collection)?;

    engine.data_block_id(*kind, name).map(owner_of_id)
}

fn element_of(path: &PropertyPath) -> Option<u32> {
    path.index.and_then(|index| u32::try_from(index).ok())
}

pub fn driver_reference_of(engine: &EngineSnapshot, path: &str) -> Option<CurveRef> {
    let parsed = parse_engine_path(path).ok()?;
    let reference = CurveRef {
        owner: owner_of(engine, &parsed.root)?,
        action: None,
        slot: None,
        path: parsed.attributes.join("."),
        index: element_of(&parsed).unwrap_or_default(),
    };
    let is_driven = engine.animated_curve(&reference).is_some_and(|curve| curve.driver.is_some());

    is_driven.then_some(reference)
}

fn span_around(points: impl Iterator<Item = [f32; 2]>) -> Option<CurveSpan> {
    points.fold(None, |span: Option<CurveSpan>, [frame, height]| {
        let found = span.unwrap_or(CurveSpan { frames: [frame; 2], values: [height; 2] });

        Some(CurveSpan {
            frames: [found.frames[0].min(frame), found.frames[1].max(frame)],
            values: [found.values[0].min(height), found.values[1].max(height)],
        })
    })
}

pub fn property_curve_span(engine: &EngineSnapshot, path: &str, all: bool) -> Option<CurveSpan> {
    let parsed = parse_engine_path(path).ok()?;
    let animation = engine.animation_data(owner_of(engine, &parsed.root)?)?;
    let slot = engine.action(animation.action?)?.slot(animation.slot?)?;
    let property = parsed.attributes.join(".");
    let element = element_of(&parsed).filter(|_| !all);
    let shown =
        slot.curves.iter().filter(|curve| curve.path == property && element.is_none_or(|index| curve.index == index));

    span_around(shown.flat_map(|curve| &curve.keys).flat_map(|key| [key.point, key.left, key.right]))
}

pub fn property_animation_action(path: &str, edit: PropertyAnimation) -> Option<AnimationAction> {
    let parsed = parse_engine_path(path).ok()?;
    let path = parsed.to_string();
    let target = |all: bool| KeyTarget::Property { path: path.clone(), all };

    Some(match edit {
        PropertyAnimation::InsertKeyframes { all } => AnimationAction::InsertKeyframes { target: target(all) },
        PropertyAnimation::DeleteKeyframes { all } => AnimationAction::DeleteKeyframes { target: target(all) },
        PropertyAnimation::ClearKeyframes { all } => AnimationAction::ClearKeyframes { target: target(all) },
        PropertyAnimation::ViewInGraphEditor { all } => {
            AnimationAction::ViewCurveInGraphEditor { path, all, isolate: false }
        }
        PropertyAnimation::AddDriver => AnimationAction::AddDrivers { path, all: false, with_variable: true },
        PropertyAnimation::EditDriver => AnimationAction::EditPropertyDriver { path },
        PropertyAnimation::RemoveDrivers { all } => AnimationAction::RemoveDrivers { path, all },
        PropertyAnimation::CopyDriver => AnimationAction::CopyDriver { path },
        PropertyAnimation::PasteDriver => AnimationAction::PasteDriver { path },
        PropertyAnimation::CopyDriverToSelected { all } => AnimationAction::CopyDriverToSelected { path, all },
        PropertyAnimation::AddToKeyingSet { all } => {
            AnimationAction::EditKeyingSets { operation: KeyingSetOperation::AddProperty { path: parsed, all } }
        }
        PropertyAnimation::RemoveFromKeyingSet => {
            AnimationAction::EditKeyingSets { operation: KeyingSetOperation::RemoveProperty { path: parsed } }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCATION_Z: &str = "objects[\"Cube\"].location[2]";

    #[test]
    fn a_single_key_row_keeps_the_element_and_an_all_row_asks_for_the_array() {
        for all in [false, true] {
            let Some(AnimationAction::InsertKeyframes { target }) =
                property_animation_action(LOCATION_Z, PropertyAnimation::InsertKeyframes { all })
            else {
                panic!("the row inserts keyframes")
            };

            assert_eq!(target, KeyTarget::Property { path: LOCATION_Z.to_owned(), all });
        }
    }

    #[test]
    fn a_span_covers_every_key_with_its_handles() {
        let span = span_around([[1.0, 5.0], [-2.0, 0.0], [10.0, 7.5]].into_iter());

        assert_eq!(span, Some(CurveSpan { frames: [-2.0, 10.0], values: [0.0, 7.5] }));
        assert_eq!(span_around(std::iter::empty()), None);
    }
}
