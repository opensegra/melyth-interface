use crate::outliner::outliner_actions::object_data_block;
use crate::outliner::outliner_data_block_kinds::every_kind_words;
use crate::outliner::outliner_data_block_kinds::{kind_word, words_of};
use crate::outliner::outliner_file_rows::FILE_ROOT;
use crate::outliner::outliner_file_rows::listed_groups;
use crate::outliner::outliner_project_libraries::ListedLibrary;
use crate::outliner::outliner_project_libraries::ListedOverrideBlock;
use crate::outliner::outliner_row_targets::LIBRARY_PREFIX;
use crate::outliner::outliner_row_targets::block_icon;
use crate::outliner::outliner_row_targets::library_icon;
use crate::outliner::outliner_row_value::RowValue;
use crate::outliner::outliner_snapshot::{FilterEntry, FilterEntryControl, OutlinerRowKind, ShownOutlinerRow};
use crate::outliner::outliner_view_state::OutlinerViewState;
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::export::property::PropertyKind;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::property_catalogue::property_definition;
use melyth_actions::outliner_view::outliner_data_blocks::OutlinerDataBlockKind;
use melyth_actions::outliner_view::outliner_settings::OutlinerSearch;
use melyth_foundation::names::variant_names::named_variant;
use melyth_operators::animate_channel_tools::property_key_states::property_key_states;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_rigging_core::action_values::key_state::KeyState;
use std::collections::BTreeSet;

pub const SHOWS_SYSTEM_OVERRIDES: &str = "showsSystemOverrides";

pub const OVERRIDE_GROUP_PREFIX: &str = "overridegroup.";

pub const OVERRIDE_BASE_PREFIX: &str = "override.";

pub const OVERRIDE_PATH_PREFIX: &str = "overridepath.";

pub const OVERRIDE_PROPERTY_PREFIX: &str = "overrideprop.";

pub const UNUSED_WARNING: &str = "This override data-block is unused";

pub const INVALID_PATH_WARNING: &str =
    "This override property does not exist in current data, it will be removed on next .melyth file save";

pub const NO_OVERRIDES_TITLE: &str = "No Library Overrides";

pub const NO_OVERRIDES_ROW: &str = "nooverrides";

pub const NO_OVERRIDES_DETAIL: &str = "Nothing in this project overrides linked data.";

pub const CURRENT_FILE_NAME: &str = "Current File";

pub const SYSTEM_OVERRIDES_TOOLTIP: &str =
    "Show the overridden properties the system keeps: matching data-block pointers and animated values";

pub fn is_animated(engine: &EngineSnapshot, path: &str) -> bool {
    let Ok(path) = PropertyPath::try_from(path.to_owned()) else { return false };
    let Ok(states) = property_key_states(engine, &path) else { return false };

    states.iter().any(|state| *state != KeyState::None)
}

pub fn is_data_block_struct(identifier: &str) -> bool {
    every_kind_words().iter().any(|words| words.owner_struct == identifier)
}

pub fn points_at_data_block(owner: &str, identifier: &str) -> bool {
    let Some(found) = property_definition(owner, identifier) else { return false };

    matches!(found.kind, PropertyKind::Pointer | PropertyKind::Collection) && is_data_block_struct(found.fixed_type)
}

pub struct ShownProperty {
    pub index: usize,
    pub labels: Vec<String>,
    pub value: Option<RowValue>,
    pub warning: Option<String>,
}

pub struct PathNode {
    pub label: String,
    pub property: Option<usize>,
    pub children: Vec<PathNode>,
}

pub fn inserted_path(nodes: &mut Vec<PathNode>, labels: &[String], property: &ShownProperty) {
    let Some((head, rest)) = labels.split_first() else { return };

    let position = match nodes.iter().position(|node| &node.label == head && !rest.is_empty()) {
        Some(found) => found,
        None => {
            nodes.push(PathNode { label: head.clone(), property: None, children: Vec::new() });

            nodes.len() - 1
        }
    };

    if rest.is_empty() {
        nodes[position].property = Some(property.index);

        return;
    }

    inserted_path(&mut nodes[position].children, rest, property);
}

pub fn path_tree(shown: &[ShownProperty]) -> Vec<PathNode> {
    let mut nodes = Vec::new();

    for property in shown {
        inserted_path(&mut nodes, &property.labels, property);
    }

    nodes
}

pub fn first_property_of(node: &PathNode) -> usize {
    node.property.or_else(|| node.children.first().map(first_property_of)).unwrap_or(0)
}

pub fn group_row(kind: DataBlockKind, id: String, depth: u32, open: bool) -> ShownOutlinerRow {
    let words = words_of(kind);

    ShownOutlinerRow {
        id,
        name: words.map_or(kind_word(kind), |words| words.plural_title).to_owned(),
        icon: words.map_or("DOT", |words| words.icon).to_owned(),
        depth,
        has_children: true,
        expanded: open,
        kind: OutlinerRowKind::DataBlockGroup,
        ..ShownOutlinerRow::default()
    }
}

pub fn system_override_filter(state: &OutlinerViewState) -> FilterEntry {
    FilterEntry {
        key: SHOWS_SYSTEM_OVERRIDES.to_owned(),
        label: "System Overrides".to_owned(),
        control: FilterEntryControl::Toggle {
            on: state.filter_flags.get(SHOWS_SYSTEM_OVERRIDES).copied().unwrap_or(false),
        },
        enabled: !state.shows_override_hierarchies(),
        tooltip: Some(SYSTEM_OVERRIDES_TOOLTIP.to_owned()),
        operator: None,
    }
}

pub fn unused_block_keys(engine: &EngineSnapshot) -> BTreeSet<DataBlockKey> {
    listed_groups(engine, OutlinerSearch::default(), None, true)
        .iter()
        .flat_map(|group| group.blocks.iter())
        .filter_map(|block| {
            let kind = named_variant::<OutlinerDataBlockKind>(&block.kind)?.data_block_kind();

            Some(DataBlockKey { kind, id: block.id })
        })
        .collect()
}

pub fn appended_path_rows(
    rows: &mut Vec<ShownOutlinerRow>,
    nodes: &[PathNode],
    shown: &[ShownProperty],
    block: &ListedOverrideBlock,
    parent: &str,
    depth: u32,
    state: &OutlinerViewState,
) {
    for node in nodes {
        let index = node.property.unwrap_or_else(|| first_property_of(node));
        let leaf = node.property.is_some();
        let prefix = if leaf { OVERRIDE_PROPERTY_PREFIX } else { OVERRIDE_PATH_PREFIX };
        let id = format!("{parent}/{prefix}{}.{}.{index}", kind_word(block.key.kind), block.key.id);
        let open = state.open_state.get(&id).copied().unwrap_or(true);
        let found = shown.iter().find(|property| property.index == index);

        rows.push(ShownOutlinerRow {
            id: id.clone(),
            name: node.label.clone(),
            icon: String::new(),
            depth,
            has_children: !node.children.is_empty(),
            expanded: open,
            kind: if leaf { OutlinerRowKind::OverrideProperty } else { OutlinerRowKind::PathLabel },
            value: if leaf { found.and_then(|property| property.value.clone()) } else { None },
            warning: if leaf { found.and_then(|property| property.warning.clone()) } else { None },
            ..ShownOutlinerRow::default()
        });

        if open {
            appended_path_rows(rows, &node.children, shown, block, &id, depth + 1, state);
        }
    }
}

pub struct BaseRowShown<'row> {
    pub block: &'row ListedOverrideBlock,
    pub id: String,
    pub depth: u32,
    pub open: bool,
    pub unused: bool,
    pub value: Option<RowValue>,
}

pub fn base_row(engine: &EngineSnapshot, shown: BaseRowShown) -> ShownOutlinerRow {
    let block = shown.block;

    ShownOutlinerRow {
        id: shown.id,
        name: block.name.clone(),
        icon: block_icon(engine, block.key),
        depth: shown.depth,
        has_children: false,
        expanded: shown.open,
        kind: OutlinerRowKind::OverrideBase,
        warning: shown.unused.then(|| UNUSED_WARNING.to_owned()),
        value: shown.value,
        ..ShownOutlinerRow::default()
    }
}

pub fn natural_children(
    engine: &EngineSnapshot,
    parent: &ListedOverrideBlock,
    pool: &[&ListedOverrideBlock],
) -> Vec<DataBlockKey> {
    let mut children = Vec::new();
    let parent_key = parent.key;

    if parent_key.kind == DataBlockKind::Object
        && let Some(object_data) = object_data_block(engine, PartId(parent_key.id))
    {
        children.push(object_data);
    }
    if parent_key.kind == DataBlockKind::Collection
        && let Some(found) = engine.project().collection(CollectionId(parent_key.id))
    {
        let objects = found.objects.iter().map(|part| DataBlockKey { kind: DataBlockKind::Object, id: part.0 });
        let nested: Vec<DataBlockKey> = engine
            .project()
            .every_collection()
            .filter(|collection| collection.parent == Some(CollectionId(parent_key.id)))
            .map(|collection| DataBlockKey { kind: DataBlockKind::Collection, id: collection.id.0 })
            .collect();

        children.extend(objects);
        children.extend(nested);
    }

    let pooled: BTreeSet<DataBlockKey> = pool.iter().map(|block| block.key).collect();

    children.retain(|child| pooled.contains(child));

    children
}

pub struct HierarchyPass<'pass> {
    pub pool: Vec<&'pass ListedOverrideBlock>,
    pub state: &'pass OutlinerViewState,
    pub unused: &'pass BTreeSet<DataBlockKey>,
}

pub fn appended_hierarchy_rows(
    engine: &EngineSnapshot,
    rows: &mut Vec<ShownOutlinerRow>,
    pass: &HierarchyPass,
    block: &ListedOverrideBlock,
    ancestors: &BTreeSet<DataBlockKey>,
    parent: &str,
    depth: u32,
) {
    let pool = pass.pool.as_slice();
    let state = pass.state;
    let unused = pass.unused;

    let id = format!("{parent}/{OVERRIDE_BASE_PREFIX}{}.{}", kind_word(block.key.kind), block.key.id);
    let open = state.open_state.get(&id).copied().unwrap_or(false);
    let children = natural_children(engine, block, pool);
    let is_unused = unused.contains(&block.key);
    let row_value = Some(RowValue::editable(block.is_system_override));
    let mut row =
        base_row(engine, BaseRowShown { block, id: id.clone(), depth, open, unused: is_unused, value: row_value });

    row.has_children = !children.is_empty();

    rows.push(row);

    if !open {
        return;
    }

    let mut seen = BTreeSet::new();

    for child in children {
        if ancestors.contains(&child) || !seen.insert(child) {
            continue;
        }

        let Some(found) = pool.iter().find(|block| block.key == child).copied() else {
            continue;
        };

        let mut deeper = ancestors.clone();

        deeper.insert(child);

        appended_hierarchy_rows(engine, rows, pass, found, &deeper, &id, depth + 1);
    }
}

pub fn hierarchy_root_rows(
    engine: &EngineSnapshot,
    state: &OutlinerViewState,
    blocks: &[ListedOverrideBlock],
    library: Option<u64>,
    parent: &str,
    depth: u32,
    unused: &BTreeSet<DataBlockKey>,
) -> Vec<ShownOutlinerRow> {
    let pass = HierarchyPass { pool: blocks.iter().collect(), state, unused };
    let roots: Vec<&ListedOverrideBlock> =
        blocks.iter().filter(|block| block.is_hierarchy_root && block.library == library).collect();
    let mut rows = Vec::new();
    let mut shown_kind = None;
    let mut group_open = true;

    for root in roots {
        let kind = root.key.kind;

        if shown_kind != Some(kind) {
            let id = format!("{parent}/{OVERRIDE_GROUP_PREFIX}{}", kind_word(kind));

            group_open = state.open_state.get(&id).copied().unwrap_or(true);
            shown_kind = Some(kind);

            rows.push(group_row(kind, id, depth, group_open));
        }
        if !group_open {
            continue;
        }

        let group_id = format!("{parent}/{OVERRIDE_GROUP_PREFIX}{}", kind_word(kind));
        let mut ancestors = BTreeSet::new();

        ancestors.insert(root.key);

        appended_hierarchy_rows(engine, &mut rows, &pass, root, &ancestors, &group_id, depth + 1);
    }

    rows
}

pub fn hierarchies_rows(
    engine: &EngineSnapshot,
    state: &OutlinerViewState,
    blocks: &[ListedOverrideBlock],
    libraries: &[ListedLibrary],
    unused: &BTreeSet<DataBlockKey>,
) -> Vec<ShownOutlinerRow> {
    let file_open = state.open_state.get(FILE_ROOT).copied().unwrap_or(true);
    let mut rows = vec![ShownOutlinerRow {
        id: FILE_ROOT.to_owned(),
        name: CURRENT_FILE_NAME.to_owned(),
        icon: "FILE_BLEND".to_owned(),
        has_children: true,
        expanded: file_open,
        kind: OutlinerRowKind::FileRoot,
        ..ShownOutlinerRow::default()
    }];

    if file_open {
        let under_file = hierarchy_root_rows(engine, state, blocks, None, FILE_ROOT, 1, unused);

        if under_file.is_empty() {
            rows.push(ShownOutlinerRow {
                id: format!("{FILE_ROOT}/{NO_OVERRIDES_ROW}"),
                name: NO_OVERRIDES_TITLE.to_owned(),
                icon: String::new(),
                depth: 1,
                faded: true,
                ..ShownOutlinerRow::default()
            });
        }

        rows.extend(under_file);
    }

    for library in libraries {
        if !blocks.iter().any(|block| block.library == Some(library.id)) {
            continue;
        }

        let id = format!("{LIBRARY_PREFIX}{}", library.id);
        let open = state.open_state.get(&id).copied().unwrap_or(true);

        rows.push(ShownOutlinerRow {
            id: id.clone(),
            name: library.name.clone(),
            icon: library_icon(library).to_owned(),
            has_children: true,
            expanded: open,
            kind: OutlinerRowKind::Library,
            tooltip: Some(library.filepath.clone()),
            ..ShownOutlinerRow::default()
        });

        if open {
            rows.extend(hierarchy_root_rows(engine, state, blocks, Some(library.id), &id, 1, unused));
        }
    }

    rows
}
