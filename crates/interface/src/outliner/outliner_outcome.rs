use crate::outliner::outliner_area_request::OutlinerAreaRequest;
use crate::outliner::outliner_snapshot::OpenChange;
use crate::outliner::outliner_view_state::OutlinerViewState;
use melyth_actions::outliner_view::outliner_settings::{OutlinerFilters, OutlinerSearch};

use crate::outliner::outliner_view_request::{filters_of, search_of};

#[derive(Clone, Debug, PartialEq)]
pub struct OutlinerSavedView {
    pub filters: OutlinerFilters,
    pub search: OutlinerSearch,
    pub open_changes: Vec<OpenChange>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum OutlinerReplyOutcome {
    Applied(bool),
    Area(OutlinerAreaRequest),
    SaveView(OutlinerSavedView),
}

impl OutlinerReplyOutcome {
    pub fn needs_refresh(&self) -> bool {
        !matches!(self, Self::Applied(false))
    }
}

pub fn saved_view_of(state: &OutlinerViewState) -> OutlinerSavedView {
    OutlinerSavedView {
        filters: filters_of(state),
        search: search_of(state),
        open_changes: state
            .unsaved_open_changes
            .iter()
            .map(|change| OpenChange { path: change.path.clone(), open: change.open })
            .collect(),
    }
}
