use crate::media_editors::clip_canvas_snapshot::ClipEditorView;

pub const CLIP_MODE_PREFIX: &str = "clip.mode_set:";
pub const CLIP_VIEW_PREFIX: &str = "clip.view_set:";
pub const CLIP_GRAPH_DISPLAY_PREFIX: &str = "clip.graph_display_set:";
pub const CLIP_DOPESHEET_DISPLAY_PREFIX: &str = "clip.dopesheet_display_set:";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClipGraphDisplayFlag {
    OnlySelected,
    Hidden,
    Frames,
    TracksMotion,
    TracksError,
}

impl ClipGraphDisplayFlag {
    pub const fn field(self) -> &'static str {
        match self {
            ClipGraphDisplayFlag::OnlySelected => "show_only_selected",
            ClipGraphDisplayFlag::Hidden => "show_hidden",
            ClipGraphDisplayFlag::Frames => "show_frames",
            ClipGraphDisplayFlag::TracksMotion => "show_tracks_motion",
            ClipGraphDisplayFlag::TracksError => "show_tracks_error",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClipDopesheetDisplayChange {
    OnlySelected(bool),
    Hidden(bool),
    InvertSort(bool),
    SortMethod(&'static str),
}

impl ClipDopesheetDisplayChange {
    fn field_and_value(self) -> (&'static str, String) {
        match self {
            ClipDopesheetDisplayChange::OnlySelected(shown) => ("show_only_selected", shown.to_string()),
            ClipDopesheetDisplayChange::Hidden(shown) => ("show_hidden", shown.to_string()),
            ClipDopesheetDisplayChange::InvertSort(inverted) => ("use_invert_sort", inverted.to_string()),
            ClipDopesheetDisplayChange::SortMethod(method) => ("sort_method", method.to_owned()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClipHeaderOperation {
    SetMode { masks: bool },
    SetView(ClipEditorView),
    SetGraphDisplay { flag: ClipGraphDisplayFlag, shown: bool },
    SetDopesheetDisplay(ClipDopesheetDisplayChange),
}

pub const fn clip_mode_identifier(masks: bool) -> &'static str {
    if masks { "MASK" } else { "TRACKING" }
}

impl ClipHeaderOperation {
    pub fn operator_id(self) -> String {
        match self {
            ClipHeaderOperation::SetMode { masks } => format!("{CLIP_MODE_PREFIX}{}", clip_mode_identifier(masks)),
            ClipHeaderOperation::SetView(view) => format!("{CLIP_VIEW_PREFIX}{}", view.identifier()),
            ClipHeaderOperation::SetGraphDisplay { flag, shown } => {
                format!("{CLIP_GRAPH_DISPLAY_PREFIX}{}:{shown}", flag.field())
            }
            ClipHeaderOperation::SetDopesheetDisplay(change) => {
                let (field, wanted) = change.field_and_value();

                format!("{CLIP_DOPESHEET_DISPLAY_PREFIX}{field}:{wanted}")
            }
        }
    }
}
