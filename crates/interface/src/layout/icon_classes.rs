use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_values::{DrawnColour, DrawnNumber};

pub const AUTO_KEYING_ICON: &str = "RECORD_ON";
pub const IDLE_ICON_ALPHA: f32 = 0.8;

const FULL_ICON_ALPHA: f32 = 1.0;
const DEFAULT_SATURATION: f32 = 0.5;

static SCENE: DrawnColour = DrawnColour::new("user_interface.icon_scene");
static COLLECTION: DrawnColour = DrawnColour::new("user_interface.icon_collection");
static OBJECT: DrawnColour = DrawnColour::new("user_interface.icon_object");
static OBJECT_DATA: DrawnColour = DrawnColour::new("user_interface.icon_object_data");
static MODIFIER: DrawnColour = DrawnColour::new("user_interface.icon_modifier");
static SHADING: DrawnColour = DrawnColour::new("user_interface.icon_shading");
static FOLDER: DrawnColour = DrawnColour::new("user_interface.icon_folder");
static AUTO_KEYING: DrawnColour = DrawnColour::new("user_interface.icon_autokey");
static ALPHA: DrawnNumber = DrawnNumber::new("user_interface.icon_alpha", FULL_ICON_ALPHA);
static SATURATION: DrawnNumber = DrawnNumber::new("user_interface.icon_saturation", DEFAULT_SATURATION);
static BORDER_INTENSITY: DrawnNumber = DrawnNumber::new("user_interface.icon_border_intensity", 0.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconClass {
    Scene,
    Collection,
    Object,
    ObjectData,
    Modifier,
    Shading,
    Folder,
}

impl IconClass {
    pub fn of(icon: &str) -> Option<IconClass> {
        let at = CLASSED_ICONS.binary_search_by(|(name, _)| (*name).cmp(icon)).ok()?;

        Some(CLASSED_ICONS[at].1)
    }

    pub fn colour(self) -> Rgba {
        match self {
            Self::Scene => SCENE.rgba(),
            Self::Collection => COLLECTION.rgba(),
            Self::Object => OBJECT.rgba(),
            Self::ObjectData => OBJECT_DATA.rgba(),
            Self::Modifier => MODIFIER.rgba(),
            Self::Shading => SHADING.rgba(),
            Self::Folder => FOLDER.rgba(),
        }
    }
}

pub fn typed_icon_colour(icon: &str) -> Option<Rgba> {
    IconClass::of(icon).map(IconClass::colour)
}

pub fn folder_icon_colour() -> Rgba {
    IconClass::Folder.colour()
}

pub fn auto_keying_colour() -> Rgba {
    AUTO_KEYING.rgba()
}

pub fn icon_alpha() -> f32 {
    ALPHA.drawn()
}

pub fn idle_tool_desaturation() -> f32 {
    (1.0 - SATURATION.drawn()).clamp(0.0, 1.0)
}

pub fn icon_outline_strength(icon: &str, tint: Rgba) -> f32 {
    let is_typed = typed_icon_colour(icon)
        .is_some_and(|colour| (colour.red, colour.green, colour.blue) == (tint.red, tint.green, tint.blue));

    if is_typed { (BORDER_INTENSITY.drawn() * tint.alpha).clamp(0.0, 1.0) } else { 0.0 }
}

static CLASSED_ICONS: [(&str, IconClass); 184] = [
    ("ARMATURE_DATA", IconClass::ObjectData),
    ("BONE_DATA", IconClass::ObjectData),
    ("BRUSH_DATA", IconClass::Shading),
    ("CAMERA_DATA", IconClass::ObjectData),
    ("CONSTRAINT", IconClass::Modifier),
    ("CONSTRAINT_BONE", IconClass::Modifier),
    ("CON_ACTION", IconClass::Modifier),
    ("CON_ARMATURE", IconClass::Modifier),
    ("CON_CAMERASOLVER", IconClass::Modifier),
    ("CON_CHILDOF", IconClass::Modifier),
    ("CON_CLAMPTO", IconClass::Modifier),
    ("CON_DISTLIMIT", IconClass::Modifier),
    ("CON_FLOOR", IconClass::Modifier),
    ("CON_FOLLOWPATH", IconClass::Modifier),
    ("CON_FOLLOWTRACK", IconClass::Modifier),
    ("CON_GEOMETRYATTRIBUTE", IconClass::Modifier),
    ("CON_KINEMATIC", IconClass::Modifier),
    ("CON_LOCKTRACK", IconClass::Modifier),
    ("CON_LOCLIKE", IconClass::Modifier),
    ("CON_LOCLIMIT", IconClass::Modifier),
    ("CON_OBJECTSOLVER", IconClass::Modifier),
    ("CON_PIVOT", IconClass::Modifier),
    ("CON_ROTLIKE", IconClass::Modifier),
    ("CON_ROTLIMIT", IconClass::Modifier),
    ("CON_SAMEVOL", IconClass::Modifier),
    ("CON_SHRINKWRAP", IconClass::Modifier),
    ("CON_SIZELIKE", IconClass::Modifier),
    ("CON_SIZELIMIT", IconClass::Modifier),
    ("CON_SPLINEIK", IconClass::Modifier),
    ("CON_STRETCHTO", IconClass::Modifier),
    ("CON_TRACKTO", IconClass::Modifier),
    ("CON_TRANSFORM", IconClass::Modifier),
    ("CON_TRANSFORM_CACHE", IconClass::Modifier),
    ("CON_TRANSLIKE", IconClass::Modifier),
    ("CURVES_DATA", IconClass::ObjectData),
    ("CURVE_DATA", IconClass::ObjectData),
    ("EMPTY_DATA", IconClass::ObjectData),
    ("FILE_FOLDER", IconClass::Folder),
    ("FOLDER_REDIRECT", IconClass::Folder),
    ("FONT_DATA", IconClass::ObjectData),
    ("GEOMETRY_NODES", IconClass::Modifier),
    ("GROUP", IconClass::Collection),
    ("HOOK", IconClass::Modifier),
    ("IMAGE_DATA", IconClass::Shading),
    ("LATTICE_DATA", IconClass::ObjectData),
    ("LIGHT", IconClass::Shading),
    ("LIGHTPROBE_PLANE", IconClass::ObjectData),
    ("LIGHTPROBE_SPHERE", IconClass::ObjectData),
    ("LIGHTPROBE_VOLUME", IconClass::ObjectData),
    ("LIGHT_AREA", IconClass::ObjectData),
    ("LIGHT_DATA", IconClass::ObjectData),
    ("LIGHT_HEMI", IconClass::ObjectData),
    ("LIGHT_POINT", IconClass::ObjectData),
    ("LIGHT_SPOT", IconClass::ObjectData),
    ("LIGHT_SUN", IconClass::ObjectData),
    ("LINE_DATA", IconClass::Shading),
    ("MATERIAL", IconClass::Shading),
    ("MATERIAL_DATA", IconClass::Shading),
    ("MESH_DATA", IconClass::ObjectData),
    ("META_DATA", IconClass::ObjectData),
    ("MODIFIER", IconClass::Modifier),
    ("MODIFIER_DATA", IconClass::Modifier),
    ("MOD_ARMATURE", IconClass::Modifier),
    ("MOD_ARRAY", IconClass::Modifier),
    ("MOD_BEVEL", IconClass::Modifier),
    ("MOD_BOOLEAN", IconClass::Modifier),
    ("MOD_BRIGHTNESS_CONTRAST", IconClass::Modifier),
    ("MOD_BUILD", IconClass::Modifier),
    ("MOD_CAST", IconClass::Modifier),
    ("MOD_CLOTH", IconClass::Modifier),
    ("MOD_COLOR_BALANCE", IconClass::Modifier),
    ("MOD_CURVE", IconClass::Modifier),
    ("MOD_CURVES", IconClass::Modifier),
    ("MOD_CURVE_TO_TUBE", IconClass::Modifier),
    ("MOD_DASH", IconClass::Modifier),
    ("MOD_DATA_TRANSFER", IconClass::Modifier),
    ("MOD_DECIM", IconClass::Modifier),
    ("MOD_DISPLACE", IconClass::Modifier),
    ("MOD_DYNAMICPAINT", IconClass::Modifier),
    ("MOD_EDGESPLIT", IconClass::Modifier),
    ("MOD_ENVELOPE", IconClass::Modifier),
    ("MOD_EXPLODE", IconClass::Modifier),
    ("MOD_FLUID", IconClass::Modifier),
    ("MOD_FLUIDSIM", IconClass::Modifier),
    ("MOD_HUE_CORRECT", IconClass::Modifier),
    ("MOD_HUE_SATURATION", IconClass::Modifier),
    ("MOD_INSTANCE", IconClass::Modifier),
    ("MOD_LATTICE", IconClass::Modifier),
    ("MOD_LENGTH", IconClass::Modifier),
    ("MOD_LINEART", IconClass::Modifier),
    ("MOD_MASK", IconClass::Modifier),
    ("MOD_MESHDEFORM", IconClass::Modifier),
    ("MOD_MIRROR", IconClass::Modifier),
    ("MOD_MULTIRES", IconClass::Modifier),
    ("MOD_NOISE", IconClass::Modifier),
    ("MOD_NORMALEDIT", IconClass::Modifier),
    ("MOD_OCEAN", IconClass::Modifier),
    ("MOD_OFFSET", IconClass::Modifier),
    ("MOD_OPACITY", IconClass::Modifier),
    ("MOD_OUTLINE", IconClass::Modifier),
    ("MOD_PARTICLES", IconClass::Modifier),
    ("MOD_PARTICLE_INSTANCE", IconClass::Modifier),
    ("MOD_PHYSICS", IconClass::Modifier),
    ("MOD_REMESH", IconClass::Modifier),
    ("MOD_SCATTER_ON_SURFACE", IconClass::Modifier),
    ("MOD_SCREW", IconClass::Modifier),
    ("MOD_SHRINKWRAP", IconClass::Modifier),
    ("MOD_SIMPLEDEFORM", IconClass::Modifier),
    ("MOD_SIMPLIFY", IconClass::Modifier),
    ("MOD_SKIN", IconClass::Modifier),
    ("MOD_SMOOTH", IconClass::Modifier),
    ("MOD_SOFT", IconClass::Modifier),
    ("MOD_SOLIDIFY", IconClass::Modifier),
    ("MOD_SUBSURF", IconClass::Modifier),
    ("MOD_THICKNESS", IconClass::Modifier),
    ("MOD_TIME", IconClass::Modifier),
    ("MOD_TINT", IconClass::Modifier),
    ("MOD_TONEMAP", IconClass::Modifier),
    ("MOD_TRIANGULATE", IconClass::Modifier),
    ("MOD_UVPROJECT", IconClass::Modifier),
    ("MOD_VERTEX_WEIGHT", IconClass::Modifier),
    ("MOD_WARP", IconClass::Modifier),
    ("MOD_WAVE", IconClass::Modifier),
    ("MOD_WHITE_BALANCE", IconClass::Modifier),
    ("MOD_WIREFRAME", IconClass::Modifier),
    ("OBJECT_DATA", IconClass::Object),
    ("OUTLINER_DATA_ARMATURE", IconClass::ObjectData),
    ("OUTLINER_DATA_CAMERA", IconClass::ObjectData),
    ("OUTLINER_DATA_CURVE", IconClass::ObjectData),
    ("OUTLINER_DATA_CURVES", IconClass::ObjectData),
    ("OUTLINER_DATA_EMPTY", IconClass::ObjectData),
    ("OUTLINER_DATA_FONT", IconClass::ObjectData),
    ("OUTLINER_DATA_GP_LAYER", IconClass::ObjectData),
    ("OUTLINER_DATA_GREASEPENCIL", IconClass::ObjectData),
    ("OUTLINER_DATA_LATTICE", IconClass::ObjectData),
    ("OUTLINER_DATA_LIGHT", IconClass::ObjectData),
    ("OUTLINER_DATA_LIGHTPROBE", IconClass::ObjectData),
    ("OUTLINER_DATA_MESH", IconClass::ObjectData),
    ("OUTLINER_DATA_META", IconClass::ObjectData),
    ("OUTLINER_DATA_POINTCLOUD", IconClass::ObjectData),
    ("OUTLINER_DATA_SPEAKER", IconClass::ObjectData),
    ("OUTLINER_DATA_SURFACE", IconClass::ObjectData),
    ("OUTLINER_DATA_VOLUME", IconClass::ObjectData),
    ("OUTLINER_OB_ARMATURE", IconClass::Object),
    ("OUTLINER_OB_CAMERA", IconClass::Object),
    ("OUTLINER_OB_CURVE", IconClass::Object),
    ("OUTLINER_OB_CURVES", IconClass::Object),
    ("OUTLINER_OB_EMPTY", IconClass::Object),
    ("OUTLINER_OB_FONT", IconClass::Object),
    ("OUTLINER_OB_FORCE_FIELD", IconClass::Object),
    ("OUTLINER_OB_GREASEPENCIL", IconClass::Object),
    ("OUTLINER_OB_GROUP_INSTANCE", IconClass::Object),
    ("OUTLINER_OB_IMAGE", IconClass::Object),
    ("OUTLINER_OB_LATTICE", IconClass::Object),
    ("OUTLINER_OB_LIGHT", IconClass::Object),
    ("OUTLINER_OB_LIGHTPROBE", IconClass::Object),
    ("OUTLINER_OB_MESH", IconClass::Object),
    ("OUTLINER_OB_META", IconClass::Object),
    ("OUTLINER_OB_POINTCLOUD", IconClass::Object),
    ("OUTLINER_OB_SPEAKER", IconClass::Object),
    ("OUTLINER_OB_SURFACE", IconClass::Object),
    ("OUTLINER_OB_VOLUME", IconClass::Object),
    ("OUTPUT", IconClass::Scene),
    ("PARTICLES", IconClass::Modifier),
    ("PARTICLE_DATA", IconClass::ObjectData),
    ("PHYSICS", IconClass::Modifier),
    ("POINTCLOUD_DATA", IconClass::ObjectData),
    ("POINTCLOUD_POINT", IconClass::ObjectData),
    ("RENDERLAYERS", IconClass::Scene),
    ("RENDER_RESULT", IconClass::Scene),
    ("SCENE", IconClass::Scene),
    ("SCENE_DATA", IconClass::Scene),
    ("SEQ_STRIP_MODIFIER", IconClass::Modifier),
    ("SHADERFX", IconClass::Modifier),
    ("SHAPEKEY_DATA", IconClass::ObjectData),
    ("SPEAKER", IconClass::ObjectData),
    ("SURFACE_DATA", IconClass::ObjectData),
    ("TEXT", IconClass::ObjectData),
    ("TEXTURE", IconClass::Shading),
    ("TEXTURE_DATA", IconClass::Shading),
    ("TOOL_SETTINGS", IconClass::Scene),
    ("VOLUME_DATA", IconClass::ObjectData),
    ("WORLD", IconClass::Shading),
    ("WORLD_DATA", IconClass::Shading),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icons_are_listed_in_order_and_found_by_name() {
        assert!(CLASSED_ICONS.is_sorted_by(|(first, _), (second, _)| first < second));
        assert_eq!(IconClass::of("OBJECT_DATA"), Some(IconClass::Object));
        assert_eq!(IconClass::of("MESH_DATA"), Some(IconClass::ObjectData));
        assert_eq!(IconClass::of("FILE_FOLDER"), Some(IconClass::Folder));
        assert_eq!(IconClass::of("ADD"), None);
    }

    #[test]
    fn only_an_icon_in_its_class_colour_can_be_outlined() {
        let plain = Rgba::new(0.123, 0.456, 0.789, 1.0);

        assert_eq!(icon_outline_strength("MESH_DATA", plain), 0.0);
        assert_eq!(icon_outline_strength("ADD", plain), 0.0);
    }
}
