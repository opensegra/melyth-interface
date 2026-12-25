use std::collections::HashMap;
use std::sync::LazyLock;

use melyth_action_values::assets::library::data::block_key::DataBlockKind;

pub struct DataBlockKindWords {
    pub kind: &'static str,
    pub block: DataBlockKind,
    pub collection: &'static str,
    pub owner_struct: &'static str,
    pub plural_title: &'static str,
    pub icon: &'static str,
}

const KIND_WORDS: [DataBlockKindWords; 27] = [
    DataBlockKindWords {
        kind: "object",
        block: DataBlockKind::Object,
        collection: "objects",
        owner_struct: "Object",
        plural_title: "Objects",
        icon: "OBJECT_DATA",
    },
    DataBlockKindWords {
        kind: "mesh",
        block: DataBlockKind::Mesh,
        collection: "meshes",
        owner_struct: "Mesh",
        plural_title: "Meshes",
        icon: "MESH_DATA",
    },
    DataBlockKindWords {
        kind: "camera",
        block: DataBlockKind::Camera,
        collection: "cameras",
        owner_struct: "Camera",
        plural_title: "Cameras",
        icon: "CAMERA_DATA",
    },
    DataBlockKindWords {
        kind: "light",
        block: DataBlockKind::Light,
        collection: "lights",
        owner_struct: "Light",
        plural_title: "Lights",
        icon: "LIGHT_DATA",
    },
    DataBlockKindWords {
        kind: "light_probe",
        block: DataBlockKind::LightProbe,
        collection: "lightprobes",
        owner_struct: "LightProbe",
        plural_title: "Light Probes",
        icon: "LIGHTPROBE_SPHERE",
    },
    DataBlockKindWords {
        kind: "curve",
        block: DataBlockKind::Curve,
        collection: "curves",
        owner_struct: "Curve",
        plural_title: "Curves",
        icon: "CURVE_DATA",
    },
    DataBlockKindWords {
        kind: "point_cloud",
        block: DataBlockKind::PointCloud,
        collection: "pointclouds",
        owner_struct: "PointCloud",
        plural_title: "Point Clouds",
        icon: "POINTCLOUD_DATA",
    },
    DataBlockKindWords {
        kind: "lattice",
        block: DataBlockKind::Lattice,
        collection: "lattices",
        owner_struct: "Lattice",
        plural_title: "Lattices",
        icon: "LATTICE_DATA",
    },
    DataBlockKindWords {
        kind: "armature",
        block: DataBlockKind::Armature,
        collection: "armatures",
        owner_struct: "Armature",
        plural_title: "Armatures",
        icon: "ARMATURE_DATA",
    },
    DataBlockKindWords {
        kind: "metaball",
        block: DataBlockKind::Metaball,
        collection: "metaballs",
        owner_struct: "MetaBall",
        plural_title: "Metaballs",
        icon: "META_DATA",
    },
    DataBlockKindWords {
        kind: "font",
        block: DataBlockKind::Font,
        collection: "fonts",
        owner_struct: "VectorFont",
        plural_title: "Fonts",
        icon: "FONT_DATA",
    },
    DataBlockKindWords {
        kind: "image",
        block: DataBlockKind::Image,
        collection: "images",
        owner_struct: "Image",
        plural_title: "Images",
        icon: "IMAGE_DATA",
    },
    DataBlockKindWords {
        kind: "hair_curves",
        block: DataBlockKind::HairCurves,
        collection: "hair_curves",
        owner_struct: "Curves",
        plural_title: "Hair Curves",
        icon: "CURVES_DATA",
    },
    DataBlockKindWords {
        kind: "grease_pencil",
        block: DataBlockKind::GreasePencil,
        collection: "grease_pencils",
        owner_struct: "GreasePencil",
        plural_title: "Grease Pencils",
        icon: "OUTLINER_DATA_GREASEPENCIL",
    },
    DataBlockKindWords {
        kind: "node_tree",
        block: DataBlockKind::NodeTree,
        collection: "node_groups",
        owner_struct: "NodeTree",
        plural_title: "Node Groups",
        icon: "NODETREE",
    },
    DataBlockKindWords {
        kind: "volume",
        block: DataBlockKind::Volume,
        collection: "volumes",
        owner_struct: "Volume",
        plural_title: "Volumes",
        icon: "VOLUME_DATA",
    },
    DataBlockKindWords {
        kind: "material",
        block: DataBlockKind::Material,
        collection: "materials",
        owner_struct: "Material",
        plural_title: "Materials",
        icon: "MATERIAL_DATA",
    },
    DataBlockKindWords {
        kind: "world",
        block: DataBlockKind::World,
        collection: "worlds",
        owner_struct: "World",
        plural_title: "Worlds",
        icon: "WORLD_DATA",
    },
    DataBlockKindWords {
        kind: "line_style",
        block: DataBlockKind::LineStyle,
        collection: "linestyles",
        owner_struct: "FreestyleLineStyle",
        plural_title: "Line Styles",
        icon: "LINE_DATA",
    },
    DataBlockKindWords {
        kind: "cache_file",
        block: DataBlockKind::CacheFile,
        collection: "cache_files",
        owner_struct: "CacheFile",
        plural_title: "Cache Files",
        icon: "FILE",
    },
    DataBlockKindWords {
        kind: "action",
        block: DataBlockKind::Action,
        collection: "actions",
        owner_struct: "Action",
        plural_title: "Actions",
        icon: "ACTION",
    },
    DataBlockKindWords {
        kind: "collection",
        block: DataBlockKind::Collection,
        collection: "collections",
        owner_struct: "Collection",
        plural_title: "Collections",
        icon: "OUTLINER_COLLECTION",
    },
    DataBlockKindWords {
        kind: "scene",
        block: DataBlockKind::Scene,
        collection: "scenes",
        owner_struct: "Scene",
        plural_title: "Scenes",
        icon: "SCENE_DATA",
    },
    DataBlockKindWords {
        kind: "brush",
        block: DataBlockKind::Brush,
        collection: "brushes",
        owner_struct: "Brush",
        plural_title: "Brushes",
        icon: "BRUSH_DATA",
    },
    DataBlockKindWords {
        kind: "texture",
        block: DataBlockKind::Texture,
        collection: "textures",
        owner_struct: "Texture",
        plural_title: "Textures",
        icon: "TEXTURE_DATA",
    },
    DataBlockKindWords {
        kind: "particle_settings",
        block: DataBlockKind::ParticleSettings,
        collection: "particles",
        owner_struct: "ParticleSettings",
        plural_title: "Particle Settings",
        icon: "PARTICLE_DATA",
    },
    DataBlockKindWords {
        kind: "palette",
        block: DataBlockKind::Palette,
        collection: "palettes",
        owner_struct: "Palette",
        plural_title: "Palettes",
        icon: "COLOR",
    },
];

pub fn every_kind_words() -> &'static [DataBlockKindWords] {
    &KIND_WORDS
}

static KIND_WORDS_BY_BLOCK: LazyLock<HashMap<DataBlockKind, &'static DataBlockKindWords>> =
    LazyLock::new(|| KIND_WORDS.iter().map(|words| (words.block, words)).collect());

pub fn words_of(block: DataBlockKind) -> Option<&'static DataBlockKindWords> {
    KIND_WORDS_BY_BLOCK.get(&block).copied()
}

pub fn listed_rank(block: DataBlockKind) -> usize {
    KIND_WORDS.iter().position(|words| words.block == block).unwrap_or(usize::MAX)
}

pub fn kind_word(block: DataBlockKind) -> &'static str {
    words_of(block).map_or("", |words| words.kind)
}
