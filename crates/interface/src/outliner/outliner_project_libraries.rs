use crate::outliner::outliner_data_block_kinds::{listed_rank, words_of};
use melyth_action_values::assets::library::data::block_key::DataBlockKey;
use melyth_action_values::assets::library::override_library::OverrideOperation;
use melyth_action_values::assets::library::override_library::OverrideOperationKind;
use melyth_action_values::assets::library::override_library::OverrideProperty;
use melyth_engine_session::snapshot_reads::SnapshotReads;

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

pub fn listed_libraries(engine: &(impl SnapshotReads + ?Sized)) -> Vec<ListedLibrary> {
    let libraries = engine.libraries();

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

pub fn listed_linked_blocks(engine: &(impl SnapshotReads + ?Sized)) -> Vec<ListedLinkedBlock> {
    let mut listed: Vec<ListedLinkedBlock> = engine
        .libraries()
        .headers
        .iter()
        .filter_map(|header| {
            let library = header.library?.0;
            let name = engine.data_block_name(header.key)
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

pub fn listed_overrides(engine: &(impl SnapshotReads + ?Sized)) -> Vec<ListedOverrideBlock> {
    let mut listed: Vec<ListedOverrideBlock> = engine
        .libraries()
        .headers
        .iter()
        .filter_map(|header| {
            let override_library = header.override_library.as_ref()?;
            let hierarchy_root = override_library.hierarchy_root;
            let name = engine.data_block_name(header.key)?;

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
    engine: &(impl SnapshotReads + ?Sized),
    block: &ListedOverrideBlock,
    rna_path: &str,
) -> Option<String> {
    let words = words_of(block.key.kind)?;
    let name = engine.data_block_name(block.key)?;
    let joined = if rna_path.starts_with('[') { rna_path.to_owned() } else { format!(".{rna_path}") };

    Some(format!("{}[\"{name}\"]{joined}", words.collection))
}
