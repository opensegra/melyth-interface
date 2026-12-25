use melyth_interface::outliner::outliner_library_rows::appended_linked_groups;
use melyth_interface::outliner::outliner_library_rows::library_row;
use melyth_interface::outliner::outliner_project_libraries::ListedLibrary;
use melyth_interface::outliner::outliner_project_libraries::ListedLinkedBlock;
use melyth_interface::outliner::outliner_project_libraries::listed_libraries;
use melyth_interface::outliner::outliner_project_libraries::listed_linked_blocks;
use melyth_interface::outliner::outliner_row_targets::LIBRARY_PREFIX;
use melyth_interface::outliner::outliner_snapshot::ShownOutlinerRow;
use melyth_interface::outliner::outliner_view_state::OutlinerViewState;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

fn appended_library_rows(
    engine: &EngineSnapshot,
    rows: &mut Vec<ShownOutlinerRow>,
    state: &OutlinerViewState,
    libraries: &[ListedLibrary],
    parent: Option<u64>,
    depth: u32,
) {
    let linked = listed_linked_blocks(engine);

    for library in libraries.iter().filter(|library| library.parent == parent) {
        let id = format!("{LIBRARY_PREFIX}{}", library.id);
        let open = state.open_state.get(&id).copied().unwrap_or(false);
        let mine: Vec<&ListedLinkedBlock> = linked.iter().filter(|block| block.library == library.id).collect();
        let nested = libraries.iter().any(|found| found.parent == Some(library.id));

        rows.push(library_row(library, depth, open, !mine.is_empty() || nested));

        if !open {
            continue;
        }

        appended_linked_groups(engine, rows, state, &mine, &id, depth + 1);
        appended_library_rows(engine, rows, state, libraries, Some(library.id), depth + 1);
    }
}

pub fn file_library_rows(engine: &EngineSnapshot, state: &OutlinerViewState) -> Vec<ShownOutlinerRow> {
    let libraries = listed_libraries(engine);
    let mut rows = Vec::new();

    appended_library_rows(engine, &mut rows, state, &libraries, None, 0);

    rows
}
