use crate::media_editors::media_editor_kind::MediaEditorKind;
use crate::media_editors::media_editor_snapshot::{SequencerStrip, SidebarTab};
use melyth_action_values::sequencer::strip::view::{PreviewDisplayMode, SequencerViewType};
use melyth_action_values::video_editing::clip_editor_kinds::{ClipEditorMode, ClipEditorViewType};
use melyth_engine_session::metadata_picture::MetadataPicture;
use melyth_engine_session::snapshot_reads::SnapshotReads;

const SEQUENCER_TOOL_TAB: (&str, &str) = ("Tool", "sidebar.sequencer.tool");
const SEQUENCER_PROXY_TAB: (&str, &str) = ("Proxy", "sidebar.sequencer.proxy");
const SEQUENCER_CACHE_TAB: (&str, &str) = ("Cache", "sidebar.sequencer.cache");
const SEQUENCER_METADATA_TAB: (&str, &str) = ("Metadata", "sidebar.sequencer.metadata");
const SEQUENCER_VIEW_TAB: (&str, &str) = ("View", "sidebar.sequencer.view");

const CLIP_TRACK_TAB: (&str, &str) = ("Track", "sidebar.clip.track");
const CLIP_STABILIZATION_TAB: (&str, &str) = ("Stabilization", "sidebar.clip.stabilization");
const CLIP_VIEW_TAB: (&str, &str) = ("View", "sidebar.clip.view");
const CLIP_FOOTAGE_TAB: (&str, &str) = ("Footage", "sidebar.clip.footage");
const CLIP_MASK_TAB: (&str, &str) = ("Mask", "sidebar.clip.mask");

const CLIP_TRACK_TOOLS_TAB: (&str, &str) = ("Track", "toolbar.clip.track");
const CLIP_SOLVE_TOOLS_TAB: (&str, &str) = ("Solve", "toolbar.clip.solve");
const CLIP_MASK_TOOLS_TAB: (&str, &str) = ("Mask", "toolbar.clip.mask");
const CLIP_ANNOTATION_TOOLS_TAB: (&str, &str) = ("Annotation", "toolbar.clip.annotation");

fn tabs_of(shown: &[((&str, &str), bool)]) -> Vec<SidebarTab> {
    shown
        .iter()
        .filter(|(_, polled)| *polled)
        .map(|((title, tab), _)| SidebarTab { title: (*title).to_owned(), tab: (*tab).to_owned() })
        .collect()
}

pub fn shows_the_editors_clip(engine: &dyn SnapshotReads) -> bool {
    engine.editors_movie_clip().is_some()
}

pub fn media_picture_metadata(engine: &dyn SnapshotReads, kind: MediaEditorKind) -> Vec<(String, String)> {
    let picture = match kind {
        MediaEditorKind::Sequencer => MetadataPicture::SequencerPreview,
        MediaEditorKind::Clip => MetadataPicture::ClipFrame,
    };

    engine.picture_metadata(picture).to_vec()
}

pub fn shows_the_sequencer_picture(view_type: SequencerViewType, display_mode: PreviewDisplayMode) -> bool {
    view_type.shows_preview() && display_mode == PreviewDisplayMode::Image
}

pub fn sequencer_sidebar_tabs(strips: &[SequencerStrip], shows_picture: bool) -> Vec<SidebarTab> {
    let has_active_strip = strips.iter().any(|strip| strip.active);

    tabs_of(&[
        (SEQUENCER_TOOL_TAB, true),
        (SEQUENCER_PROXY_TAB, has_active_strip),
        (SEQUENCER_CACHE_TAB, has_active_strip),
        (SEQUENCER_VIEW_TAB, true),
        (SEQUENCER_METADATA_TAB, shows_picture),
    ])
}

pub fn clip_sidebar_tabs(engine: &dyn SnapshotReads) -> Vec<SidebarTab> {
    let shows_the_clip_view = engine.clip_editor().view_type == ClipEditorViewType::Clip;
    let shows_clip = shows_the_editors_clip(engine) && shows_the_clip_view;
    let tracking = shows_clip && engine.clip_editor().mode == ClipEditorMode::Tracking;
    let masking = shows_clip && engine.clip_editor().mode == ClipEditorMode::Mask;

    tabs_of(&[
        (CLIP_TRACK_TAB, tracking),
        (CLIP_MASK_TAB, masking),
        (CLIP_STABILIZATION_TAB, shows_clip),
        (CLIP_VIEW_TAB, shows_clip),
        (CLIP_FOOTAGE_TAB, shows_the_clip_view),
    ])
}

pub fn clip_toolbar_tabs(engine: &dyn SnapshotReads) -> Vec<SidebarTab> {
    let editor = engine.clip_editor();

    if editor.view_type != ClipEditorViewType::Clip {
        return Vec::new();
    }

    let tracking = shows_the_editors_clip(engine) && editor.mode == ClipEditorMode::Tracking;
    let masking = engine.edited_mask().is_some() && editor.mode == ClipEditorMode::Mask;

    tabs_of(&[
        (CLIP_TRACK_TOOLS_TAB, tracking),
        (CLIP_SOLVE_TOOLS_TAB, tracking),
        (CLIP_MASK_TOOLS_TAB, masking),
        (CLIP_ANNOTATION_TOOLS_TAB, true),
    ])
}
