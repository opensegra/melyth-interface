use crate::media_editors::clip_header_operation::{
    ClipDopesheetDisplayChange, ClipGraphDisplayFlag, ClipHeaderOperation,
};
use crate::media_editors::media_widget_press::MediaWidgetPress;
use melyth_action_values::video_editing::clip_editor_kinds::ClipEditorMode;
use melyth_actions::actions_clip::clip_action::ClipAction;
use melyth_actions::operator_ids::Action;
use melyth_foundation::names::variant_names::named_variant;

fn graph_display_action(flag: ClipGraphDisplayFlag, shown: bool) -> ClipAction {
    let wanted = |listed: ClipGraphDisplayFlag| (listed == flag).then_some(shown);

    ClipAction::GraphDisplaySet {
        show_tracks_motion: wanted(ClipGraphDisplayFlag::TracksMotion),
        show_tracks_error: wanted(ClipGraphDisplayFlag::TracksError),
        show_frames: wanted(ClipGraphDisplayFlag::Frames),
        show_only_selected: wanted(ClipGraphDisplayFlag::OnlySelected),
        show_hidden: wanted(ClipGraphDisplayFlag::Hidden),
    }
}

fn dopesheet_display_action(change: ClipDopesheetDisplayChange) -> ClipAction {
    let (mut sort_method, mut use_invert_sort, mut show_only_selected, mut show_hidden) = (None, None, None, None);

    match change {
        ClipDopesheetDisplayChange::SortMethod(method) => sort_method = named_variant(method),
        ClipDopesheetDisplayChange::InvertSort(inverted) => use_invert_sort = Some(inverted),
        ClipDopesheetDisplayChange::OnlySelected(shown) => show_only_selected = Some(shown),
        ClipDopesheetDisplayChange::Hidden(shown) => show_hidden = Some(shown),
    }

    ClipAction::DopesheetDisplaySet { sort_method, use_invert_sort, show_only_selected, show_hidden, clip: None }
}

pub fn clip_header_action(operation: ClipHeaderOperation) -> Action {
    let action = match operation {
        ClipHeaderOperation::SetMode { masks } => {
            let mode = if masks { ClipEditorMode::Mask } else { ClipEditorMode::Tracking };

            ClipAction::ModeSet { mode: Some(mode) }
        }
        ClipHeaderOperation::SetView(view) => ClipAction::ViewSet { view: named_variant(view.identifier()) },
        ClipHeaderOperation::SetGraphDisplay { flag, shown } => graph_display_action(flag, shown),
        ClipHeaderOperation::SetDopesheetDisplay(change) => dopesheet_display_action(change),
    };

    Action::from(action)
}

pub fn clip_widget_action(press: &MediaWidgetPress) -> Option<Action> {
    let action = match press {
        MediaWidgetPress::GraphKnot { frame, height } => {
            ClipAction::GraphSelect { location: Some([*frame, *height]), region_size: None, extend: None, clip: None }
        }
        MediaWidgetPress::ClipChannel { index } => {
            ClipAction::DopesheetSelectChannel { channel: Some(*index), location: None, extend: None, clip: None }
        }
        _ => return None,
    };

    Some(Action::from(action))
}
