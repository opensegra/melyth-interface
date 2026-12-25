pub mod outliner_commands;
pub mod outliner_data_api_rows;
pub mod outliner_file_rows;
pub mod outliner_filter_entries;
pub mod outliner_library_rows;
pub mod outliner_menu_commands;
pub mod outliner_menus;
pub mod outliner_only_commands;
pub mod outliner_override_rows;
pub mod outliner_row_targets;
pub mod outliner_view_rows;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::outliner::outliner_context_menu::OutlinerPopup;
use melyth_interface::outliner::outliner_data_api_rows::data_api_snapshot;
use melyth_interface::outliner::outliner_outcome::OutlinerReplyOutcome;
use melyth_interface::outliner::outliner_view_request::{CASE_SENSITIVE, EXACT_MATCH, OBJECT_STATE};

use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_actions::outliner_view::outliner_settings::OutlinerFilters;
use melyth_foundation::names::variant_names::variant_name_or_empty;
use melyth_interface::outliner::outliner_snapshot::OutlinerSnapshot;
use melyth_interface::outliner::outliner_view_state::{DATA_API_DISPLAY, LIBRARY_OVERRIDES_DISPLAY, OutlinerViewState};
use melyth_interface::popup::menu_list_spec::MenuListSpec;
use melyth_interface::tree::changed_fields::changes_stay_within;
use melyth_screen_values::screen_layout::editor_kind::OutlinerDisplay;

use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::outliner::outliner_operator::OutlinerOperator;
use melyth_interface::view_state::melyth_screen_hosts::SavedOutlinerView;

pub fn outliner_view_state_from_saved(
    display: &str,
    saved: &SavedOutlinerView,
    shows_melyth_tools: bool,
) -> OutlinerViewState {
    let mut state = OutlinerViewState::showing(display);

    for key in OutlinerFilters::FLAG_KEYS {
        if let Some(on) = saved.filters.flag(key) {
            state.filter_flags.insert(key.to_owned(), on);
        }
    }

    state.filter_choices.insert(OBJECT_STATE.to_owned(), variant_name_or_empty(&saved.filters.object_state));
    state.search_text = saved.search.text.clone();
    state.filter_flags.insert(EXACT_MATCH.to_owned(), saved.search.exact_match);
    state.filter_flags.insert(CASE_SENSITIVE.to_owned(), saved.search.case_sensitive);
    state.open_state = saved.open_state.clone();
    state.shows_melyth_tools = shows_melyth_tools;

    state
}

pub fn outliner_snapshot_in_view(
    engine: &dyn SnapshotReads,
    state: &OutlinerViewState,
    area: &str,
) -> OutlinerSnapshot {
    match state.display.as_str() {
        "blenderFile" | "unusedData" => outliner_file_rows::data_block_snapshot(engine, state),
        LIBRARY_OVERRIDES_DISPLAY => outliner_override_rows::override_snapshot(engine, state),
        DATA_API_DISPLAY => data_api_snapshot(engine, state),
        _ => outliner_view_rows::view_layer_snapshot(engine, state, area),
    }
}

pub fn outliner_snapshot_patch(
    engine: &dyn SnapshotReads,
    state: &OutlinerViewState,
    area: &str,
    previous: &OutlinerSnapshot,
    changed: &[FieldKey],
) -> Option<OutlinerSnapshot> {
    let view_layer_rows = !matches!(
        OutlinerDisplay::of_id(&state.display),
        Some(
            OutlinerDisplay::BlenderFile
                | OutlinerDisplay::UnusedData
                | OutlinerDisplay::LibraryOverrides
                | OutlinerDisplay::DataApi
        )
    );

    if !view_layer_rows || !changes_stay_within(changed, &[DataField::Selection, DataField::Active]) {
        return None;
    }

    outliner_view_rows::view_layer_selection_patch(engine, state, area, previous)
}

pub fn outliner_popup_content(engine: &dyn SnapshotReads, popup: &OutlinerPopup) -> Option<MenuListSpec> {
    outliner_menus::outliner_popup_content(engine, popup)
}

pub fn apply_outliner_operator_for_view(
    melyth: &mut MelythEngine,
    operator: OutlinerOperator,
    state: &OutlinerViewState,
    area: &str,
) -> OutlinerReplyOutcome {
    let outcome = outliner_commands::apply_typed_outliner_operator(melyth, operator, state, area);

    if outcome.needs_refresh() {
        melyth.note_unpublished_change();
    }

    outcome
}
