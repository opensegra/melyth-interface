use crate::ffi_outliner::melyth_outliner_snapshot::outliner_library_rows::file_library_rows;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface::outliner::outliner_file_rows::{UNUSED_DATA, every_data_block_kind, listed_groups};
use melyth_interface::outliner::outliner_file_rows::{block_row, file_rows, kind_choice, unused_rows};
use melyth_interface::outliner::outliner_filter_entries::displays_shown;
use melyth_interface::outliner::outliner_library_rows::unused_library_rows;
use melyth_interface::outliner::outliner_snapshot::{
    OutlinerHeaderShown, OutlinerMessage, OutlinerSnapshot, RestrictionColumns,
};
use melyth_interface::outliner::outliner_view_request::search_of;
use melyth_interface::outliner::outliner_view_state::OutlinerViewState;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub fn data_block_snapshot(engine: &EngineSnapshot, state: &OutlinerViewState) -> OutlinerSnapshot {
    let (display, displays) = displays_shown(state);
    let unused_only = state.display == UNUSED_DATA;
    let type_filter = state.type_filter();
    let listed = listed_groups(engine, search_of(state), type_filter, unused_only);
    let mut type_choices: Vec<ChoiceOption> = every_data_block_kind().iter().map(|kind| kind_choice(kind)).collect();

    if !type_choices.iter().any(|choice| choice.identifier == state.type_filter_kind) {
        type_choices.push(kind_choice(&state.type_filter_kind));
    }

    let mut rows = match (type_filter, unused_only) {
        (Some(_), _) => {
            listed.iter().flat_map(|group| group.blocks.iter()).map(|block| block_row(engine, block, None, 0)).collect()
        }
        (None, true) => unused_rows(engine, &listed),
        (None, false) => file_rows(engine, state, &listed),
    };

    if type_filter.is_none() {
        let libraries = match unused_only {
            true => unused_library_rows(engine, state),
            false => file_library_rows(engine, state),
        };

        rows.extend(libraries);
    }

    let message = (unused_only && listed.is_empty() && rows.is_empty()).then(|| OutlinerMessage {
        title: "No Unused Data".to_owned(),
        detail: "Every data-block has a user or a fake user.".to_owned(),
    });
    let footnote = (unused_only && !listed.is_empty())
        .then(|| "Data with no users and no fake user is not saved. Turn on its fake user to keep it.".to_owned());

    OutlinerSnapshot {
        display,
        displays,
        header: OutlinerHeaderShown {
            shows_search: true,
            is_filtered: !state.search_text.is_empty() || state.type_filter_on,
            shows_type_filter: true,
            type_filter_on: state.type_filter_on,
            type_kind: Some(kind_choice(&state.type_filter_kind)),
            type_choices,
            shows_purge: unused_only,
            ..OutlinerHeaderShown::default()
        },
        rows: rows.into(),
        columns: RestrictionColumns { shows_users: true, ..RestrictionColumns::none() },
        message,
        footnote,
        ..OutlinerSnapshot::default()
    }
}
