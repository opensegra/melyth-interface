use crate::outliner::outliner_data_block_kinds::{kind_word, words_of};
use crate::outliner::outliner_project_libraries::ListedLibrary;
use crate::outliner::outliner_project_libraries::ListedLinkedBlock;
use crate::outliner::outliner_project_libraries::listed_libraries;
use crate::outliner::outliner_row_targets::LIBRARY_PREFIX;
use crate::outliner::outliner_row_targets::block_icon;
use crate::outliner::outliner_row_targets::library_icon;
use crate::outliner::outliner_snapshot::{OutlinerRowKind, ShownOutlinerRow};
use crate::outliner::outliner_view_state::OutlinerViewState;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub const MISSING_TOOLTIP: &str = "This library file was not found";

pub const PACKED_TOOLTIP: &str = "This library's data is kept inside this project";

pub fn library_tooltip(library: &ListedLibrary) -> String {
    let note = match (library.is_missing, library.is_packed) {
        (true, _) => Some(MISSING_TOOLTIP),
        (false, true) => Some(PACKED_TOOLTIP),
        (false, false) => None,
    };

    match note {
        Some(note) => format!("{}\n{note}", library.filepath),
        None => library.filepath.clone(),
    }
}

pub fn linked_block_row(
    engine: &EngineSnapshot,
    block: &ListedLinkedBlock,
    parent: &str,
    depth: u32,
) -> ShownOutlinerRow {
    ShownOutlinerRow {
        id: format!("{parent}/block.{}.{}", kind_word(block.key.kind), block.key.id),
        name: block.name.clone(),
        icon: block_icon(engine, block.key),
        depth,
        kind: OutlinerRowKind::DataBlock,
        faded: block.is_indirect,
        tooltip: block.is_missing.then(|| MISSING_TOOLTIP.to_owned()),
        ..ShownOutlinerRow::default()
    }
}

pub fn appended_linked_groups(
    engine: &EngineSnapshot,
    rows: &mut Vec<ShownOutlinerRow>,
    state: &OutlinerViewState,
    blocks: &[&ListedLinkedBlock],
    parent: &str,
    depth: u32,
) {
    let mut shown_kind = None;
    let mut group_open = true;
    let mut group_id = String::new();

    for block in blocks {
        if shown_kind != Some(block.key.kind) {
            let words = words_of(block.key.kind);

            group_id = format!("{parent}/group.{}", kind_word(block.key.kind));
            group_open = state.open_state.get(&group_id).copied().unwrap_or(false);
            shown_kind = Some(block.key.kind);

            rows.push(ShownOutlinerRow {
                id: group_id.clone(),
                name: words.map_or(kind_word(block.key.kind), |words| words.plural_title).to_owned(),
                icon: words.map_or("DOT", |words| words.icon).to_owned(),
                depth,
                has_children: true,
                expanded: group_open,
                kind: OutlinerRowKind::DataBlockGroup,
                ..ShownOutlinerRow::default()
            });
        }
        if group_open {
            rows.push(linked_block_row(engine, block, &group_id, depth + 1));
        }
    }
}

pub fn library_row(library: &ListedLibrary, depth: u32, open: bool, has_children: bool) -> ShownOutlinerRow {
    ShownOutlinerRow {
        id: format!("{LIBRARY_PREFIX}{}", library.id),
        name: library.name.clone(),
        icon: library_icon(library).to_owned(),
        depth,
        has_children,
        expanded: open,
        kind: OutlinerRowKind::Library,
        tooltip: Some(library_tooltip(library)),
        ..ShownOutlinerRow::default()
    }
}

pub fn unused_library_rows(engine: &EngineSnapshot, state: &OutlinerViewState) -> Vec<ShownOutlinerRow> {
    let unused: Vec<ListedLibrary> =
        listed_libraries(engine).into_iter().filter(|library| library.linked_blocks == 0).collect();
    let mut rows = Vec::new();

    for library in &unused {
        let id = format!("{LIBRARY_PREFIX}{}", library.id);
        let open = state.open_state.get(&id).copied().unwrap_or(false);

        rows.push(library_row(library, 0, open, false));
    }

    rows
}
