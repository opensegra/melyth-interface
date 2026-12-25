use crate::outliner::outliner_view_state::OutlinerViewState;
use melyth_actions::outliner_view::outliner_settings::{OutlinerFilters, OutlinerSearch, OutlinerViewRequest};
use melyth_foundation::names::variant_names::named_variant;
use melyth_screen_values::screen_layout::editor_kind::OutlinerDisplay;

pub const SYNC_SELECTION: &str = "sync_selection";
pub const SYNC_SELECTION_TOOLTIP: &str = "Keep the Outliner's selection and the scene's the same. Off, the Outliner keeps its own selection, \
     and its own operations act on that";
pub const EXACT_MATCH: &str = "exactMatch";
pub const CASE_SENSITIVE: &str = "caseSensitive";
pub const OBJECT_STATE: &str = "objectState";
pub const SHOWS_OBJECTS: &str = "showsObjects";
pub const OBJECT_STATES: [&str; 5] = ["All", "Visible", "Selected", "Active", "Selectable"];

pub fn search_flag(state: &OutlinerViewState, key: &str) -> bool {
    state.filter_flags.get(key).copied().unwrap_or(false)
}

pub fn search_of(state: &OutlinerViewState) -> OutlinerSearch {
    OutlinerSearch {
        text: state.search_text.clone(),
        exact_match: search_flag(state, EXACT_MATCH),
        case_sensitive: search_flag(state, CASE_SENSITIVE),
    }
}

pub fn filters_of(state: &OutlinerViewState) -> OutlinerFilters {
    let mut filters = OutlinerFilters::default();

    for (key, on) in &state.filter_flags {
        if let Some(flag) = filters.flag_mut(key) {
            *flag = *on;
        }
    }

    if let Some(chosen) = state.filter_choices.get(OBJECT_STATE).and_then(|chosen| named_variant(chosen)) {
        filters.object_state = chosen;
    }

    filters
}

pub fn view_request_of(state: &OutlinerViewState) -> OutlinerViewRequest {
    OutlinerViewRequest {
        filters: filters_of(state),
        search: search_of(state),
        open_state: state.open_state.clone(),
        shows_scenes: state.display == OutlinerDisplay::Scenes.id(),
        shows_melyth_tools: state.shows_melyth_tools,
    }
}

pub fn filter_on(filters: &OutlinerFilters, key: &str) -> bool {
    filters.flag(key).unwrap_or(false)
}
