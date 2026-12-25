use crate::outliner::outliner_data_block_kinds::words_of;
use crate::outliner::outliner_project_libraries::ListedLibrary;
use crate::outliner::outliner_snapshot::OutlinerRowKind;
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::reference::ReferenceId;
use melyth_action_values::document::scene_id::SceneId;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::light::data::LightType;
use melyth_actions::outliner_view::outliner_data_blocks::OutlinerDataBlockKind;
use melyth_foundation::names::variant_names::named_variant;
use melyth_operators::editing_scene_core::outliner_data_block_facts::outliner_object_kind;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

#[derive(Clone, Debug, PartialEq)]
pub enum RowTarget {
    Scene(u64),
    StoredCollection(u64),
    StoredObject(u64),
    ViewLayer(usize),
    SceneCollection,
    References,
    Reference(u64),
    Collection(u64),
    Object(u64),
    ObjectData(u64),
    Pose(u64),
    Bone { object: u64, bone: usize, posed: bool },
    BoneCollections(u64),
    BoneCollection { object: u64, index: usize },
    Constraints { object: u64, bone: usize },
    Constraint { object: u64, bone: usize, index: usize },
    Skeleton,
    FileRoot,
    Group(String),
    Block(DataBlockKey),
    Library(u64),
    OverrideGroup(String),
    OverrideBase(DataBlockKey),
    OverrideProperty { block: DataBlockKey, index: usize },
    PathLabel,
    Rna(String),
    Unknown,
}

pub const RNA_ROW_PREFIX: &str = "rna:";

pub fn number_at(numbers: &[&str], position: usize) -> Option<u64> {
    numbers.get(position).and_then(|number| number.parse().ok())
}

pub fn index_at(numbers: &[&str], position: usize) -> Option<usize> {
    number_at(numbers, position).and_then(|number| usize::try_from(number).ok())
}

pub fn last_key(row_path: &str) -> &str {
    row_path.rsplit('/').next().unwrap_or(row_path)
}

pub fn armature_target(prefix: &str, numbers: &[&str]) -> Option<RowTarget> {
    let object = number_at(numbers, 0)?;

    match prefix {
        "pose" => Some(RowTarget::Pose(object)),
        "pose-bone" => Some(RowTarget::Bone { object, bone: index_at(numbers, 1)?, posed: true }),
        "bone" => Some(RowTarget::Bone { object, bone: index_at(numbers, 1)?, posed: false }),
        "bone-collections" => Some(RowTarget::BoneCollections(object)),
        "bone-collection" => Some(RowTarget::BoneCollection { object, index: index_at(numbers, 1)? }),
        "bone-constraints" => Some(RowTarget::Constraints { object, bone: index_at(numbers, 1)? }),
        "bone-constraint" => {
            Some(RowTarget::Constraint { object, bone: index_at(numbers, 1)?, index: index_at(numbers, 2)? })
        }
        _ => None,
    }
}

pub fn override_target(prefix: &str, numbers: &[&str]) -> Option<RowTarget> {
    let word = numbers.first().copied();
    let block = || Some(DataBlockKey { kind: block_kind_named(word?)?, id: number_at(numbers, 1)? });

    match prefix {
        "overridegroup" => word.map(|word| RowTarget::OverrideGroup(word.to_owned())),
        "override" => block().map(RowTarget::OverrideBase),
        "overridepath" => Some(RowTarget::PathLabel),
        "overrideprop" => Some(RowTarget::OverrideProperty { block: block()?, index: index_at(numbers, 2)? }),
        _ => None,
    }
}

fn block_kind_named(word: &str) -> Option<DataBlockKind> {
    named_variant::<OutlinerDataBlockKind>(word)
        .map(OutlinerDataBlockKind::data_block_kind)
        .or_else(|| named_variant::<DataBlockKind>(word))
}

pub fn parse_row_target(row_path: &str) -> RowTarget {
    let key = last_key(row_path);

    if let Some(path) = key.strip_prefix(RNA_ROW_PREFIX) {
        return RowTarget::Rna(path.to_owned());
    }

    let mut words = key.split('.');
    let prefix = words.next().unwrap_or("");
    let numbers: Vec<&str> = words.collect();
    let first = number_at(&numbers, 0);

    let target = match (prefix, first) {
        ("scene", None) => Some(RowTarget::SceneCollection),
        ("scene", Some(id)) => Some(RowTarget::Scene(id)),
        ("stored-collection", Some(id)) => Some(RowTarget::StoredCollection(id)),
        ("stored-object", Some(id)) => Some(RowTarget::StoredObject(id)),
        ("layer", Some(_)) => index_at(&numbers, 0).map(RowTarget::ViewLayer),
        ("references", _) => Some(RowTarget::References),
        ("reference", Some(id)) => Some(RowTarget::Reference(id)),
        ("collection", Some(id)) => Some(RowTarget::Collection(id)),
        ("object", Some(id)) => Some(RowTarget::Object(id)),
        ("contents", Some(id)) => Some(RowTarget::ObjectData(id)),
        ("skeleton", _) => Some(RowTarget::Skeleton),
        ("file", _) => Some(RowTarget::FileRoot),
        ("library", Some(id)) => Some(RowTarget::Library(id)),
        ("group", _) => numbers.first().map(|kind| RowTarget::Group((*kind).to_owned())),
        ("block", _) => match (numbers.first().and_then(|word| block_kind_named(word)), number_at(&numbers, 1)) {
            (Some(kind), Some(id)) => Some(RowTarget::Block(DataBlockKey { kind, id })),
            _ => None,
        },
        _ => armature_target(prefix, &numbers).or_else(|| override_target(prefix, &numbers)),
    };

    target.unwrap_or(RowTarget::Unknown)
}

pub fn object_icon_word(engine: &EngineSnapshot, object: u64) -> &'static str {
    engine.project().part(PartId(object)).map_or("EMPTY", |part| outliner_object_kind(&part.kind).icon_word())
}

pub fn object_icon(engine: &EngineSnapshot, object: u64) -> String {
    format!("OUTLINER_OB_{}", object_icon_word(engine, object))
}

pub fn object_data_icon(engine: &EngineSnapshot, object: u64) -> String {
    let light_icon = match engine.project().light_of(PartId(object)).map(|light| light.light_type) {
        Some(LightType::Point) => "LIGHT_POINT",
        Some(LightType::Sun) => "LIGHT_SUN",
        Some(LightType::Spot) => "LIGHT_SPOT",
        Some(LightType::Area) => "LIGHT_AREA",
        None => return format!("OUTLINER_DATA_{}", object_icon_word(engine, object)),
    };

    light_icon.to_owned()
}

pub fn data_block_icon(kind: &str) -> &'static str {
    match kind {
        "cache_files" => "FILE",
        "cameras" => "CAMERA_DATA",
        "collections" => "OUTLINER_COLLECTION",
        "curves" => "CURVE_DATA",
        "fonts" => "FONT_DATA",
        "hair_curves" => "CURVES_DATA",
        "lattices" => "LATTICE_DATA",
        "lights" => "LIGHT_DATA",
        "materials" => "MATERIAL_DATA",
        "meshes" => "MESH_DATA",
        "metaballs" => "META_DATA",
        "objects" => "OBJECT_DATA",
        "point_clouds" => "POINTCLOUD_DATA",
        "scenes" => "SCENE_DATA",
        "volumes" => "VOLUME_DATA",
        "worlds" => "WORLD_DATA",
        "light_probes" => "LIGHTPROBE_SPHERE",
        _ => "DOT",
    }
}

pub fn collection_icon(engine: &EngineSnapshot, id: CollectionId) -> String {
    let tag = engine.project().collection(id).and_then(|collection| collection.color_tag.tag_number());

    match tag {
        Some(number) => format!("COLLECTION_COLOR_{number:02}"),
        None => "OUTLINER_COLLECTION".to_owned(),
    }
}

pub fn icon_of(engine: &EngineSnapshot, target: &RowTarget) -> String {
    let fixed = match target {
        RowTarget::Scene(_) => "SCENE_DATA",
        RowTarget::ViewLayer(_) => "RENDERLAYERS",
        RowTarget::SceneCollection | RowTarget::StoredCollection(_) => "OUTLINER_COLLECTION",
        RowTarget::Collection(id) => return collection_icon(engine, CollectionId(*id)),
        RowTarget::References => "IMAGE_REFERENCE",
        RowTarget::Reference(_) => "IMAGE_DATA",
        RowTarget::Pose(_) => "POSE_HLT",
        RowTarget::Bone { .. } => "BONE_DATA",
        RowTarget::BoneCollections(_) | RowTarget::BoneCollection { .. } => "GROUP_BONE",
        RowTarget::Constraints { .. } | RowTarget::Constraint { .. } => "CONSTRAINT_BONE",
        RowTarget::Skeleton => "ARMATURE_DATA",
        RowTarget::FileRoot => "FILE_BLEND",
        RowTarget::Group(kind) => data_block_icon(kind),
        RowTarget::Block(key) => words_of(key.kind).map_or("DOT", |words| words.icon),
        RowTarget::Library(_) => "LIBRARY_DATA_DIRECT",
        RowTarget::OverrideGroup(_) | RowTarget::OverrideBase(_) => "LIBRARY_DATA_OVERRIDE",
        RowTarget::OverrideProperty { .. } | RowTarget::PathLabel | RowTarget::Rna(_) => "RNA",
        RowTarget::Object(object) | RowTarget::StoredObject(object) => return object_icon(engine, *object),
        RowTarget::ObjectData(object) => return object_data_icon(engine, *object),
        RowTarget::Unknown => "DOT",
    };

    fixed.to_owned()
}

pub fn kind_of(target: &RowTarget) -> OutlinerRowKind {
    match target {
        RowTarget::Scene(_) => OutlinerRowKind::Scene,
        RowTarget::StoredCollection(_) | RowTarget::StoredObject(_) => OutlinerRowKind::StoredRow,
        RowTarget::ViewLayer(_) => OutlinerRowKind::ViewLayer,
        RowTarget::SceneCollection => OutlinerRowKind::SceneCollection,
        RowTarget::Collection(_) => OutlinerRowKind::Collection,
        RowTarget::Object(_) => OutlinerRowKind::Object,
        RowTarget::ObjectData(_) => OutlinerRowKind::ObjectData,
        RowTarget::Pose(_) => OutlinerRowKind::Pose,
        RowTarget::Bone { .. } => OutlinerRowKind::Bone,
        RowTarget::BoneCollections(_) | RowTarget::BoneCollection { .. } => OutlinerRowKind::BoneCollection,
        RowTarget::Constraints { .. } | RowTarget::Constraint { .. } => OutlinerRowKind::Constraint,
        RowTarget::References | RowTarget::Reference(_) => OutlinerRowKind::Reference,
        RowTarget::Skeleton => OutlinerRowKind::Skeleton,
        RowTarget::FileRoot => OutlinerRowKind::FileRoot,
        RowTarget::Group(_) => OutlinerRowKind::DataBlockGroup,
        RowTarget::Block(_) => OutlinerRowKind::DataBlock,
        RowTarget::Library(_) => OutlinerRowKind::Library,
        RowTarget::OverrideGroup(_) => OutlinerRowKind::DataBlockGroup,
        RowTarget::OverrideBase(_) => OutlinerRowKind::OverrideBase,
        RowTarget::OverrideProperty { .. } => OutlinerRowKind::OverrideProperty,
        RowTarget::PathLabel => OutlinerRowKind::PathLabel,
        RowTarget::Rna(_) => OutlinerRowKind::RnaProperty,
        RowTarget::Unknown => OutlinerRowKind::Other,
    }
}

pub fn collection_name(engine: &EngineSnapshot, id: CollectionId) -> Option<String> {
    let project = engine.project();

    project
        .collections()
        .iter()
        .chain(project.pooled_collections())
        .chain(project.linking_collections())
        .find(|collection| collection.id == id)
        .map(|collection| collection.name.clone())
}

pub fn object_name(engine: &EngineSnapshot, id: PartId) -> Option<String> {
    let project = engine.project();

    project.parts().iter().chain(project.pooled_parts()).find(|part| part.id == id).map(|part| part.name.clone())
}

pub fn bone_name(engine: &EngineSnapshot, object: u64, bone: usize) -> Option<String> {
    engine
        .project()
        .armature_of(PartId(object))
        .and_then(|armature| armature.bones.get(bone))
        .map(|found| found.name.clone())
}

pub fn constraint_name(engine: &EngineSnapshot, object: u64, bone: usize, index: usize) -> Option<String> {
    let bone_name = bone_name(engine, object, bone)?;
    let pose = engine.project().part(PartId(object))?.pose.as_ref()?;

    pose.channels
        .iter()
        .find(|channel| channel.name == bone_name)
        .and_then(|channel| channel.constraints.get(index))
        .map(|constraint| constraint.name.clone())
}

pub const LIBRARY_PREFIX: &str = "library.";

pub const LIBRARY_ICON: &str = "LIBRARY_DATA_DIRECT";

pub const BROKEN_LIBRARY_ICON: &str = "LIBRARY_DATA_BROKEN";

pub fn block_icon(engine: &EngineSnapshot, block: DataBlockKey) -> String {
    match block.kind {
        DataBlockKind::Object => object_icon(engine, block.id),
        DataBlockKind::Collection => collection_icon(engine, CollectionId(block.id)),
        kind => words_of(kind).map_or("DOT", |words| words.icon).to_owned(),
    }
}

pub fn name_of(engine: &EngineSnapshot, target: &RowTarget, data_name: Option<&str>) -> Option<String> {
    let project = engine.project();

    match target {
        RowTarget::Scene(id) => project.scenes().by_id(SceneId(*id)).map(|scene| scene.name.clone()),
        RowTarget::ViewLayer(index) => {
            project.active_scene().and_then(|scene| scene.view_layers.get(*index)).map(|layer| layer.name.clone())
        }
        RowTarget::SceneCollection => Some("Scene Collection".to_owned()),
        RowTarget::References => Some(format!("References  {}", project.references().len())),
        RowTarget::Reference(id) => project
            .references()
            .by_id(ReferenceId(*id))
            .map(|reference| format!("{} · {}", reference.name, reference.view.label())),
        RowTarget::Collection(id) | RowTarget::StoredCollection(id) => collection_name(engine, CollectionId(*id)),
        RowTarget::Object(id) | RowTarget::StoredObject(id) => object_name(engine, PartId(*id)),
        RowTarget::ObjectData(_) => data_name.map(str::to_owned),
        RowTarget::Pose(_) => Some("Pose".to_owned()),
        RowTarget::Bone { object, bone, .. } => bone_name(engine, *object, *bone),
        RowTarget::BoneCollections(_) => Some("Bone Collections".to_owned()),
        RowTarget::BoneCollection { object, index } => project
            .armature_of(PartId(*object))
            .and_then(|armature| armature.collections.get(*index))
            .map(|found| found.name.clone()),
        RowTarget::Constraints { .. } => Some("Constraints".to_owned()),
        RowTarget::Constraint { object, bone, index } => constraint_name(engine, *object, *bone, *index),
        RowTarget::Skeleton => {
            project.skeleton().as_ref().map(|skeleton| format!("Skeleton  {} joints", skeleton.joints.len()))
        }
        RowTarget::FileRoot => Some("Current File".to_owned()),
        RowTarget::Group(_) | RowTarget::Block(_) | RowTarget::Unknown => None,
        RowTarget::Library(id) => crate::outliner::outliner_project_libraries::listed_libraries(engine)
            .into_iter()
            .find(|library| library.id == *id)
            .map(|library| library.name),
        RowTarget::OverrideGroup(_)
        | RowTarget::OverrideBase(_)
        | RowTarget::OverrideProperty { .. }
        | RowTarget::PathLabel
        | RowTarget::Rna(_) => None,
    }
}

pub fn library_icon(library: &ListedLibrary) -> &'static str {
    if library.is_missing { BROKEN_LIBRARY_ICON } else { LIBRARY_ICON }
}
