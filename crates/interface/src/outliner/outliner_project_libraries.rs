use crate::outliner::outliner_data_block_kinds::{listed_rank, words_of};
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::assets::library::override_library::OverrideOperation;
use melyth_action_values::assets::library::override_library::OverrideOperationKind;
use melyth_action_values::assets::library::override_library::OverrideProperty;
use melyth_action_values::document::armature_id::ArmatureId;
use melyth_action_values::document::brush_id::BrushId;
use melyth_action_values::document::cache_file_id::CacheFileId;
use melyth_action_values::document::camera_id::CameraId;
use melyth_action_values::document::curve_id::CurveId;
use melyth_action_values::document::font_data::FontId;
use melyth_action_values::document::hair_curves_id::HairCurvesId;
use melyth_action_values::document::lattice_id::LatticeId;
use melyth_action_values::document::light_id::LightId;
use melyth_action_values::document::material_id::MaterialId;
use melyth_action_values::document::mesh_id::MeshId;
use melyth_action_values::document::metaball_id::MetaballId;
use melyth_action_values::document::palette_id::PaletteId;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::point_cloud_id::PointCloudId;
use melyth_action_values::document::scene_id::SceneId;
use melyth_action_values::document::texture_id::TextureId;
use melyth_action_values::document::volume_id::VolumeId;
use melyth_action_values::grease_pencil::image::data::ImageId;
use melyth_action_values::rigging::drivers::action::ActionId;
use melyth_action_values::rigging::light::probe_id::LightProbeId;
use melyth_action_values::rigging::line_style::id::LineStyleId;
use melyth_action_values::rigging::node_tree::id::NodeTreeId;
use melyth_action_values::rigging::world_id::WorldId;
use melyth_action_values::simulation::physics::particle::ParticleSettingsId;
use melyth_grease_pencil::data::grease_pencil::GreasePencil;
use melyth_operators::select_core::engine::engine_reads::EngineReads;

pub struct ListedLibrary {
    pub id: u64,
    pub name: String,
    pub filepath: String,
    pub parent: Option<u64>,
    pub is_packed: bool,
    pub is_missing: bool,
    pub is_archive: bool,
    pub linked_blocks: usize,
}

pub struct ListedOverrideProperty {
    pub rna_path: String,
    pub operation_label: Option<&'static str>,
    pub is_locked: bool,
    pub pointers_match_reference: bool,
}

pub struct ListedOverrideBlock {
    pub key: DataBlockKey,
    pub name: String,
    pub library: Option<u64>,
    pub hierarchy_root: DataBlockKey,
    pub is_hierarchy_root: bool,
    pub is_system_override: bool,
    pub is_unused: bool,
    pub properties: Vec<ListedOverrideProperty>,
}

pub fn operation_label(operations: &[OverrideOperation]) -> Option<&'static str> {
    let named =
        operations.iter().map(|operation| operation.operation).find(|kind| *kind != OverrideOperationKind::Replace)?;

    match named {
        OverrideOperationKind::InsertAfter | OverrideOperationKind::InsertBefore => Some("Added through override"),
        OverrideOperationKind::Noop => Some("Protected from override"),
        OverrideOperationKind::Add => Some("Additive override"),
        OverrideOperationKind::Subtract => Some("Subtractive override"),
        OverrideOperationKind::Multiply => Some("Multiplicative override"),
        OverrideOperationKind::Replace | OverrideOperationKind::Custom => Some("Custom override"),
    }
}

pub fn listed_property(property: &OverrideProperty) -> ListedOverrideProperty {
    let operations = &property.operations;

    ListedOverrideProperty {
        rna_path: property.rna_path.clone(),
        operation_label: operation_label(operations),
        is_locked: property.is_locked(),
        pointers_match_reference: !operations.is_empty()
            && operations.iter().all(|operation| operation.id_pointer_matches_reference),
    }
}

pub fn listed_libraries(engine: &(impl EngineReads + ?Sized)) -> Vec<ListedLibrary> {
    let libraries = engine.project().libraries();

    libraries
        .libraries
        .iter()
        .map(|library| ListedLibrary {
            id: library.id.0,
            name: library.name.clone(),
            filepath: library.filepath.clone(),
            parent: library.parent.map(|parent| parent.0),
            is_packed: library.is_packed,
            is_missing: library.is_missing,
            is_archive: library.is_archive,
            linked_blocks: libraries.headers.iter().filter(|header| header.library == Some(library.id)).count(),
        })
        .collect()
}

pub struct ListedLinkedBlock {
    pub library: u64,
    pub key: DataBlockKey,
    pub name: String,
    pub is_indirect: bool,
    pub is_missing: bool,
}

pub fn block_name(engine: &(impl EngineReads + ?Sized), block: DataBlockKey) -> Option<String> {
    let project = engine.project();
    let id = block.id;
    let named: Option<String> = match block.kind {
        DataBlockKind::Object => project.parts().by_id(PartId(id)).map(|found| found.name.clone()),
        DataBlockKind::Mesh => project.meshes().by_id(MeshId(id)).map(|found| found.name.clone()),
        DataBlockKind::Camera => project.cameras().by_id(CameraId(id)).map(|found| found.name.clone()),
        DataBlockKind::Light => project.lights().by_id(LightId(id)).map(|found| found.name.clone()),
        DataBlockKind::LightProbe => project.light_probes().by_id(LightProbeId(id)).map(|found| found.name.clone()),
        DataBlockKind::Curve => project.curves().by_id(CurveId(id)).map(|found| found.name.clone()),
        DataBlockKind::PointCloud => project.point_clouds().by_id(PointCloudId(id)).map(|found| found.name.clone()),
        DataBlockKind::Lattice => project.lattices().by_id(LatticeId(id)).map(|found| found.name.clone()),
        DataBlockKind::Armature => project.armatures().by_id(ArmatureId(id)).map(|found| found.name.clone()),
        DataBlockKind::Metaball => project.metaballs().by_id(MetaballId(id)).map(|found| found.name.clone()),
        DataBlockKind::Font => project.fonts().by_id(FontId(id)).map(|found| found.name.clone()),
        DataBlockKind::Image => project.images().by_id(ImageId(id)).map(|found| found.name.clone()),
        DataBlockKind::HairCurves => project.hair_curves().by_id(HairCurvesId(id)).map(|found| found.name.clone()),
        DataBlockKind::GreasePencil => {
            project.grease_pencils().of::<GreasePencil>().find(|found| found.id.0 == id).map(|found| found.name.clone())
        }
        DataBlockKind::NodeTree => project.node_trees().by_id(NodeTreeId(id)).map(|found| found.name.clone()),
        DataBlockKind::Volume => project.volumes().by_id(VolumeId(id)).map(|found| found.name.clone()),
        DataBlockKind::Material => project.materials().by_id(MaterialId(id)).map(|found| found.name.clone()),
        DataBlockKind::World => project.worlds().by_id(WorldId(id)).map(|found| found.name.clone()),
        DataBlockKind::LineStyle => project.line_styles().by_id(LineStyleId(id)).map(|found| found.name.clone()),
        DataBlockKind::CacheFile => project.cache_files().by_id(CacheFileId(id)).map(|found| found.name.clone()),
        DataBlockKind::Action => project.actions().by_id(ActionId(id)).map(|found| found.name.clone()),
        DataBlockKind::Collection => {
            project.every_collection().find(|found| found.id.0 == id).map(|found| found.name.clone())
        }
        DataBlockKind::Scene => project.scenes().by_id(SceneId(id)).map(|found| found.name.clone()),
        DataBlockKind::Brush => project.brushes().by_id(BrushId(id)).map(|found| found.name.clone()),
        DataBlockKind::Texture => project.textures().by_id(TextureId(id)).map(|found| found.name.clone()),
        DataBlockKind::ParticleSettings => {
            project.particle_settings().by_id(ParticleSettingsId(id)).map(|found| found.name.clone())
        }
        DataBlockKind::Palette => project.palettes().by_id(PaletteId(id)).map(|found| found.name.clone()),
    };

    named
}

pub fn listed_linked_blocks(engine: &(impl EngineReads + ?Sized)) -> Vec<ListedLinkedBlock> {
    let mut listed: Vec<ListedLinkedBlock> = engine
        .project()
        .libraries()
        .headers
        .iter()
        .filter_map(|header| {
            let library = header.library?.0;
            let name = block_name(engine, header.key)
                .or_else(|| (!header.library_name.is_empty()).then(|| header.library_name.clone()))?;

            Some(ListedLinkedBlock {
                library,
                key: header.key,
                name,
                is_indirect: header.is_indirect,
                is_missing: header.is_missing,
            })
        })
        .collect();

    listed.sort_by(|held, other| {
        listed_rank(held.key.kind).cmp(&listed_rank(other.key.kind)).then_with(|| held.name.cmp(&other.name))
    });

    listed
}

pub fn listed_overrides(engine: &(impl EngineReads + ?Sized)) -> Vec<ListedOverrideBlock> {
    let mut listed: Vec<ListedOverrideBlock> = engine
        .project()
        .libraries()
        .headers
        .iter()
        .filter_map(|header| {
            let override_library = header.override_library.as_ref()?;
            let hierarchy_root = override_library.hierarchy_root;
            let name = block_name(engine, header.key)?;

            Some(ListedOverrideBlock {
                is_hierarchy_root: hierarchy_root == header.key,
                key: header.key,
                name,
                library: header.library.map(|library| library.0),
                hierarchy_root,
                is_system_override: override_library.is_system_override,
                is_unused: false,
                properties: override_library.properties.iter().map(listed_property).collect(),
            })
        })
        .collect();

    listed.sort_by(|held, other| {
        listed_rank(held.key.kind).cmp(&listed_rank(other.key.kind)).then_with(|| held.name.cmp(&other.name))
    });

    listed
}

pub fn override_property_path(
    engine: &(impl EngineReads + ?Sized),
    block: &ListedOverrideBlock,
    rna_path: &str,
) -> Option<String> {
    let words = words_of(block.key.kind)?;
    let name = block_name(engine, block.key)?;
    let joined = if rna_path.starts_with('[') { rna_path.to_owned() } else { format!(".{rna_path}") };

    Some(format!("{}[\"{name}\"]{joined}", words.collection))
}
