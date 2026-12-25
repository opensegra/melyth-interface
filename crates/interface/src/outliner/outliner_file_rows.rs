use crate::outliner::outliner_row_targets::data_block_icon;
use crate::outliner::outliner_snapshot::{OutlinerRowKind, RowUsers, ShownOutlinerRow};
use crate::outliner::outliner_view_state::OutlinerViewState;
use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_actions::outliner_view::outliner_data_blocks::{
    OutlinerDataBlockKind, OutlinerDataBlockRequest, OutlinerListedDataBlock, listed_data_block_groups,
};
use melyth_actions::outliner_view::outliner_settings::OutlinerSearch;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_foundation::names::variant_names::{named_variant, variant_name_or_empty};
use melyth_operators::editing_scene_core::outliner_data_block_facts::outliner_data_block_fact;
use melyth_operators::editing_scene_core::outliner_data_block_facts::outliner_data_block_facts;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use std::sync::OnceLock;

pub const FILE_ROOT: &str = "file";

pub const UNUSED_DATA: &str = "unusedData";

pub struct ListedBlock {
    pub kind: String,
    pub id: u64,
    pub name: String,
    pub shown_users: usize,
    pub fake_user: Option<bool>,
    pub orphan: bool,
    pub highlighted: bool,
    pub property_collection: Option<String>,
}

pub struct ListedGroup {
    pub kind: String,
    pub blocks: Vec<ListedBlock>,
}

pub fn listed_block(block: &OutlinerListedDataBlock) -> ListedBlock {
    ListedBlock {
        kind: variant_name_or_empty(&block.kind),
        id: block.id,
        name: block.name.clone(),
        shown_users: block.shown_users,
        fake_user: block.fake_user,
        orphan: block.is_orphan,
        highlighted: block.is_highlighted,
        property_collection: block.property_collection.clone(),
    }
}

pub fn listed_groups(
    engine: &(impl EngineReads + ?Sized),
    search: OutlinerSearch,
    type_filter: Option<&str>,
    unused_only: bool,
) -> Vec<ListedGroup> {
    match type_filter {
        Some(kind) => match named_variant::<OutlinerDataBlockKind>(kind) {
            Some(found) => groups_listed(engine, search, Some(found), unused_only),
            None => Vec::new(),
        },
        None => groups_listed(engine, search, None, unused_only),
    }
}

pub fn listed_block_of(engine: &(impl EngineReads + ?Sized), kind: DataBlockKind, id: u64) -> Option<ListedBlock> {
    let listed = OutlinerDataBlockKind::of_data_block_kind(kind)?;

    outliner_data_block_fact(engine.project(), listed, id).map(|fact| listed_block(&fact.listed()))
}

pub fn blocks_of_kind(engine: &(impl EngineReads + ?Sized), kind: DataBlockKind) -> Vec<ListedBlock> {
    let Some(listed) = OutlinerDataBlockKind::of_data_block_kind(kind) else { return Vec::new() };

    groups_listed(engine, OutlinerSearch::default(), Some(listed), false)
        .into_iter()
        .flat_map(|group| group.blocks)
        .collect()
}

fn groups_listed(
    engine: &(impl EngineReads + ?Sized),
    search: OutlinerSearch,
    type_filter: Option<OutlinerDataBlockKind>,
    unused_only: bool,
) -> Vec<ListedGroup> {
    let request = OutlinerDataBlockRequest { search, type_filter, unused_only };
    let facts = outliner_data_block_facts(engine.project());

    listed_data_block_groups(&facts, &request)
        .iter()
        .map(|group| ListedGroup {
            kind: variant_name_or_empty(&group.kind),
            blocks: group.blocks.iter().map(listed_block).collect(),
        })
        .collect()
}

pub fn every_data_block_kind() -> &'static [String] {
    static KINDS: OnceLock<Vec<String>> = OnceLock::new();

    KINDS.get_or_init(|| OutlinerDataBlockKind::ALL.iter().map(variant_name_or_empty).collect())
}

pub fn kind_title(kind: &str) -> String {
    named_variant::<OutlinerDataBlockKind>(kind).map_or_else(|| kind.to_owned(), |found| found.title().to_owned())
}

pub fn block_row(engine: &EngineSnapshot, block: &ListedBlock, parent: Option<&str>, depth: u32) -> ShownOutlinerRow {
    let key = format!("block.{}.{}", block.kind, block.id);
    let project = engine.project();
    let selected = match block.kind.as_str() {
        "objects" => project.selection().selected.contains(&PartId(block.id)),
        "collections" => project.selected_collection_ids().contains(&CollectionId(block.id)),
        _ => false,
    };
    let icon = match block.kind.as_str() {
        "objects" => crate::outliner::outliner_row_targets::object_icon(engine, block.id),
        "collections" => crate::outliner::outliner_row_targets::collection_icon(engine, CollectionId(block.id)),
        kind => data_block_icon(kind).to_owned(),
    };

    ShownOutlinerRow {
        id: parent.map_or_else(|| key.clone(), |parent| format!("{parent}/{key}")),
        name: block.name.clone(),
        icon,
        depth,
        selected,
        kind: OutlinerRowKind::DataBlock,
        highlighted: block.highlighted,
        users: Some(RowUsers { shown_users: block.shown_users, fake_user: block.fake_user, orphan: block.orphan }),
        renamable: true,
        ..ShownOutlinerRow::default()
    }
}

pub fn file_rows(engine: &EngineSnapshot, state: &OutlinerViewState, groups: &[ListedGroup]) -> Vec<ShownOutlinerRow> {
    if groups.is_empty() {
        return Vec::new();
    }

    let searching = !state.search_text.is_empty();
    let file_open = state.open_state.get(FILE_ROOT).copied().unwrap_or(true);
    let mut rows = vec![ShownOutlinerRow {
        id: FILE_ROOT.to_owned(),
        name: "Current File".to_owned(),
        icon: "FILE_BLEND".to_owned(),
        has_children: true,
        expanded: file_open,
        kind: OutlinerRowKind::FileRoot,
        ..ShownOutlinerRow::default()
    }];

    if !file_open {
        return rows;
    }

    for group in groups {
        let id = format!("{FILE_ROOT}/group.{}", group.kind);
        let open = searching || state.open_state.get(&id).copied().unwrap_or(false);

        rows.push(group_row(&group.kind, id.clone(), 1, !group.blocks.is_empty(), open));

        if open {
            rows.extend(group.blocks.iter().map(|block| block_row(engine, block, Some(&id), 2)));
        }
    }

    rows
}

pub fn unused_rows(engine: &EngineSnapshot, groups: &[ListedGroup]) -> Vec<ShownOutlinerRow> {
    let mut rows = Vec::new();

    for group in groups {
        let id = format!("group.{}", group.kind);

        rows.push(group_row(&group.kind, id.clone(), 0, false, false));
        rows.extend(group.blocks.iter().map(|block| block_row(engine, block, Some(&id), 1)));
    }

    rows
}

pub fn kind_choice(kind: &str) -> ChoiceOption {
    ChoiceOption {
        identifier: kind.to_owned(),
        label: kind_title(kind),
        icon: Some(data_block_icon(kind).to_owned()),
        tooltip: None,
        arrives: None,
    }
}

pub fn group_row(kind: &str, id: String, depth: u32, has_children: bool, expanded: bool) -> ShownOutlinerRow {
    ShownOutlinerRow {
        id,
        name: kind_title(kind),
        icon: data_block_icon(kind).to_owned(),
        depth,
        has_children,
        expanded,
        kind: OutlinerRowKind::DataBlockGroup,
        ..ShownOutlinerRow::default()
    }
}
