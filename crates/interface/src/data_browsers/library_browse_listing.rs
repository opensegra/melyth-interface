use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_foundation::file_browser_view::file_browser_entry::{FileBrowserEntry, FileKind};
use melyth_foundation::file_browser_view::library_browse_place::LibraryBrowsePlace;
use melyth_engine_session::library_listing::{LibraryListing, LinkedLibraryBlock, listed_library};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryBrowseCategory {
    Scene,
    Animation,
    Object,
    Geometry,
    Shading,
    Image,
    Environment,
    Other,
}

impl LibraryBrowseCategory {
    pub const ALL: [LibraryBrowseCategory; 8] = [
        LibraryBrowseCategory::Scene,
        LibraryBrowseCategory::Animation,
        LibraryBrowseCategory::Object,
        LibraryBrowseCategory::Geometry,
        LibraryBrowseCategory::Shading,
        LibraryBrowseCategory::Image,
        LibraryBrowseCategory::Environment,
        LibraryBrowseCategory::Other,
    ];

    pub fn identifier(self) -> &'static str {
        match self {
            LibraryBrowseCategory::Scene => "category_scene",
            LibraryBrowseCategory::Animation => "category_animation",
            LibraryBrowseCategory::Object => "category_object",
            LibraryBrowseCategory::Geometry => "category_geometry",
            LibraryBrowseCategory::Shading => "category_shading",
            LibraryBrowseCategory::Image => "category_image",
            LibraryBrowseCategory::Environment => "category_environment",
            LibraryBrowseCategory::Other => "category_misc",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            LibraryBrowseCategory::Scene => "Scenes",
            LibraryBrowseCategory::Animation => "Animations",
            LibraryBrowseCategory::Object => "Objects & Collections",
            LibraryBrowseCategory::Geometry => "Geometry",
            LibraryBrowseCategory::Shading => "Shading",
            LibraryBrowseCategory::Image => "Images & Sounds",
            LibraryBrowseCategory::Environment => "Environment",
            LibraryBrowseCategory::Other => "Miscellaneous",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            LibraryBrowseCategory::Scene => "SCENE_DATA",
            LibraryBrowseCategory::Animation => "ANIM_DATA",
            LibraryBrowseCategory::Object => "GROUP",
            LibraryBrowseCategory::Geometry => "GEOMETRY_NODES",
            LibraryBrowseCategory::Shading => "MATERIAL_DATA",
            LibraryBrowseCategory::Image => "IMAGE_DATA",
            LibraryBrowseCategory::Environment => "WORLD_DATA",
            LibraryBrowseCategory::Other => "GREASEPENCIL",
        }
    }

    pub fn of_kind(kind: DataBlockKind) -> LibraryBrowseCategory {
        match kind {
            DataBlockKind::Scene => LibraryBrowseCategory::Scene,
            DataBlockKind::Action => LibraryBrowseCategory::Animation,
            DataBlockKind::Object | DataBlockKind::Collection => LibraryBrowseCategory::Object,
            DataBlockKind::Armature
            | DataBlockKind::Curve
            | DataBlockKind::Lattice
            | DataBlockKind::Metaball
            | DataBlockKind::Mesh
            | DataBlockKind::HairCurves
            | DataBlockKind::PointCloud
            | DataBlockKind::Volume => LibraryBrowseCategory::Geometry,
            DataBlockKind::LineStyle | DataBlockKind::Material | DataBlockKind::NodeTree | DataBlockKind::Texture => {
                LibraryBrowseCategory::Shading
            }
            DataBlockKind::Image => LibraryBrowseCategory::Image,
            DataBlockKind::Camera | DataBlockKind::Light | DataBlockKind::LightProbe | DataBlockKind::World => {
                LibraryBrowseCategory::Environment
            }
            DataBlockKind::Brush
            | DataBlockKind::GreasePencil
            | DataBlockKind::ParticleSettings
            | DataBlockKind::Palette
            | DataBlockKind::Font
            | DataBlockKind::CacheFile => LibraryBrowseCategory::Other,
        }
    }

    pub fn of_identifier(identifier: &str) -> Option<LibraryBrowseCategory> {
        LibraryBrowseCategory::ALL.into_iter().find(|category| category.identifier() == identifier)
    }
}

fn group_entry(place: &LibraryBrowsePlace, group: &str) -> FileBrowserEntry {
    FileBrowserEntry::new(
        &format!("{}/{group}", place.library_filepath),
        group,
        true,
        None,
        None,
        Some(FileKind::Folder),
        false,
    )
}

fn block_entry(place: &LibraryBrowsePlace, group: &str, name: &str) -> FileBrowserEntry {
    FileBrowserEntry::new(
        &format!("{}/{group}/{name}", place.library_filepath),
        name,
        false,
        None,
        None,
        Some(FileKind::Other),
        false,
    )
}

fn listed_blocks_of<'a>(groups: &'a LibraryListing, group: &str, assets_only: bool) -> Vec<&'a LinkedLibraryBlock> {
    let Some(listed) = groups.get(group) else {
        return Vec::new();
    };

    listed.blocks.iter().filter(|block| !assets_only || block.is_asset).collect()
}

pub fn library_browse_entries(
    place: &LibraryBrowsePlace,
    shown_categories: &[LibraryBrowseCategory],
    assets_only: bool,
) -> Vec<FileBrowserEntry> {
    let Some(groups) = listed_library(&place.library_filepath) else {
        return Vec::new();
    };

    match &place.group {
        None => groups
            .iter()
            .filter(|(_, listed)| shown_categories.contains(&LibraryBrowseCategory::of_kind(listed.kind)))
            .filter(|(group, _)| !listed_blocks_of(&groups, group, assets_only).is_empty())
            .map(|(group, _)| group_entry(place, group))
            .collect(),
        Some(group) => listed_blocks_of(&groups, group, assets_only)
            .into_iter()
            .map(|block| block_entry(place, group, &block.name))
            .collect(),
    }
}
