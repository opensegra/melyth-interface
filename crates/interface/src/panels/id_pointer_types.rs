use std::collections::HashMap;
use std::sync::OnceLock;

use melyth_interface_draw::layout_tree::PropertyControl;

const ID_POINTER_TYPES: &[(&str, &str, &str)] = &[
    ("Action", "Action", "ACTION"),
    ("Annotation", "Grease Pencil", "OUTLINER_DATA_GREASEPENCIL"),
    ("Armature", "Armature", "ARMATURE_DATA"),
    ("Brush", "Brush", "BRUSH_DATA"),
    ("CacheFile", "Cache File", "FILE"),
    ("Camera", "Camera", "CAMERA_DATA"),
    ("Collection", "Collection", "GROUP"),
    ("Curve", "Curve", "CURVE_DATA"),
    ("Curves", "Curves", "CURVES_DATA"),
    ("FreestyleLineStyle", "Line Style", "LINE_DATA"),
    ("GreasePencil", "Grease Pencil v3", "OUTLINER_DATA_GREASEPENCIL"),
    ("Image", "Image", "IMAGE_DATA"),
    ("Key", "Key", "SHAPEKEY_DATA"),
    ("Lattice", "Lattice", "LATTICE_DATA"),
    ("Library", "Library", "LIBRARY_DATA_DIRECT"),
    ("Light", "Light", "LIGHT_DATA"),
    ("LightProbe", "Light Probe", "OUTLINER_DATA_LIGHTPROBE"),
    ("Mask", "Mask", "MOD_MASK"),
    ("Material", "Material", "MATERIAL_DATA"),
    ("Mesh", "Mesh", "MESH_DATA"),
    ("MetaBall", "Metaball", "META_DATA"),
    ("MovieClip", "Movie Clip", "SEQUENCE"),
    ("NodeTree", "Node Tree", "NODETREE"),
    ("Object", "Object", "OBJECT_DATA"),
    ("PaintCurve", "Paint Curve", "CURVE_BEZCURVE"),
    ("Palette", "Palette", "COLOR"),
    ("ParticleSettings", "Particle", "PARTICLE_DATA"),
    ("PointCloud", "Point Cloud", "POINTCLOUD_DATA"),
    ("Scene", "Scene", "SCENE_DATA"),
    ("Screen", "Screen", "WORKSPACE"),
    ("Sound", "Sound", "SOUND"),
    ("Speaker", "Speaker", "SPEAKER"),
    ("Text", "Text", "TEXT"),
    ("Texture", "Texture", "TEXTURE_DATA"),
    ("VectorFont", "Font", "FILE_FONT"),
    ("Volume", "Volume", "VOLUME_DATA"),
    ("WorkSpace", "Workspace", "WORKSPACE"),
    ("World", "World", "WORLD_DATA"),
];

pub fn id_pointer_control(pointed_type: &str) -> Option<PropertyControl> {
    static MAP: OnceLock<HashMap<&'static str, (&'static str, &'static str)>> = OnceLock::new();

    MAP.get_or_init(|| {
        ID_POINTER_TYPES.iter().map(|(name, placeholder, icon)| (*name, (*placeholder, *icon))).collect()
    })
    .get(pointed_type)
    .map(|(placeholder, icon)| PropertyControl::IdPointer {
        placeholder: (*placeholder).to_owned(),
        icon: (*icon).to_owned(),
    })
}
