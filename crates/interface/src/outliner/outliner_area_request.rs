use crate::outliner::outliner_snapshot::OpenChange;
use crate::outliner::outliner_view_state::OutlinerViewOpening;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutlinerAreaRequest {
    StartRename { row: String },
    Open(OutlinerViewOpening),
    Reveal { changes: Vec<OpenChange>, scroll_to: Option<String> },
    FocusSearch,
    ClearSearch,
}
