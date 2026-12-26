use crate::media_editors::clip_canvas_snapshot::ClipEditorView;

const MASK_EDITING: &str = "Mask Editing";
const CLIP_EDITOR: &str = "Clip Editor";
const TIME_SCRUB: &str = "Clip Time Scrub";
const GRAPH_EDITOR: &str = "Clip Graph Editor";
const DOPESHEET_EDITOR: &str = "Clip Dopesheet Editor";

pub const fn clip_pointer_keymaps(view: ClipEditorView, masking: bool) -> &'static [&'static str] {
    match view {
        ClipEditorView::Clip if masking => &["User Interface", "Frames", MASK_EDITING, "Clip", CLIP_EDITOR],
        ClipEditorView::Clip => &["User Interface", "Frames", "Clip", CLIP_EDITOR],
        ClipEditorView::Graph => &["User Interface", "Frames", "Clip", TIME_SCRUB, GRAPH_EDITOR],
        ClipEditorView::DopeSheet => &["User Interface", "Frames", "Clip", TIME_SCRUB, DOPESHEET_EDITOR],
    }
}

pub const fn unread_clip_keymaps(view: ClipEditorView, masking: bool) -> &'static [&'static str] {
    match (view, masking) {
        (ClipEditorView::Clip, true) => &[TIME_SCRUB, GRAPH_EDITOR, DOPESHEET_EDITOR],
        (ClipEditorView::Clip, false) => &[MASK_EDITING, TIME_SCRUB, GRAPH_EDITOR, DOPESHEET_EDITOR],
        (ClipEditorView::Graph, _) => &[MASK_EDITING, CLIP_EDITOR, DOPESHEET_EDITOR],
        (ClipEditorView::DopeSheet, _) => &[MASK_EDITING, CLIP_EDITOR, GRAPH_EDITOR],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_view_reads_the_keymap_of_another() {
        for view in ClipEditorView::EVERY {
            for masking in [false, true] {
                for unread in unread_clip_keymaps(view, masking) {
                    assert!(!clip_pointer_keymaps(view, masking).contains(unread), "{view:?} reads {unread}");
                }
            }
        }

        assert!(clip_pointer_keymaps(ClipEditorView::Clip, true).contains(&MASK_EDITING));
    }
}
