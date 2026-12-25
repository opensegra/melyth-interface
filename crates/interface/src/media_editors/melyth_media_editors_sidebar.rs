use crate::media_editors::media_editor_snapshot::{SequencerStrip, SidebarTab};
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_action_values::video_editing::clip_editor_kinds::{ClipEditorMode, ClipEditorViewType};

const SEQUENCER_TOOL_TAB: (&str, &str) = ("Tool", "sidebar.sequencer.tool");
const SEQUENCER_PROXY_TAB: (&str, &str) = ("Proxy", "sidebar.sequencer.proxy");
const SEQUENCER_CACHE_TAB: (&str, &str) = ("Cache", "sidebar.sequencer.cache");
const SEQUENCER_VIEW_TAB: (&str, &str) = ("View", "sidebar.sequencer.view");

const CLIP_TRACK_TAB: (&str, &str) = ("Track", "sidebar.clip.track");
const CLIP_STABILIZATION_TAB: (&str, &str) = ("Stabilization", "sidebar.clip.stabilization");
const CLIP_VIEW_TAB: (&str, &str) = ("View", "sidebar.clip.view");
const CLIP_FOOTAGE_TAB: (&str, &str) = ("Footage", "sidebar.clip.footage");
const CLIP_MASK_TAB: (&str, &str) = ("Mask", "sidebar.clip.mask");

fn tabs_of(shown: &[((&str, &str), bool)]) -> Vec<SidebarTab> {
    shown
        .iter()
        .filter(|(_, polled)| *polled)
        .map(|((title, tab), _)| SidebarTab { title: (*title).to_owned(), tab: (*tab).to_owned() })
        .collect()
}

pub fn shows_the_editors_clip(engine: &EngineSnapshot) -> bool {
    let Some(scene) = engine.project().active_scene() else { return false };
    let Some(clip) = scene.active_clip else { return false };

    engine.project().movie_clips().contains_id(clip)
}

pub fn sequencer_sidebar_tabs(strips: &[SequencerStrip]) -> Vec<SidebarTab> {
    let has_active_strip = strips.iter().any(|strip| strip.active);

    tabs_of(&[
        (SEQUENCER_TOOL_TAB, true),
        (SEQUENCER_PROXY_TAB, has_active_strip),
        (SEQUENCER_CACHE_TAB, has_active_strip),
        (SEQUENCER_VIEW_TAB, true),
    ])
}

pub fn clip_sidebar_tabs(engine: &EngineSnapshot) -> Vec<SidebarTab> {
    let shows_the_clip_view = engine.view().clip_editor.view_type == ClipEditorViewType::Clip;
    let shows_clip = shows_the_editors_clip(engine) && shows_the_clip_view;
    let tracking = shows_clip && engine.view().clip_editor.mode == ClipEditorMode::Tracking;
    let masking = shows_clip && engine.view().clip_editor.mode == ClipEditorMode::Mask;

    tabs_of(&[
        (CLIP_TRACK_TAB, tracking),
        (CLIP_MASK_TAB, masking),
        (CLIP_STABILIZATION_TAB, shows_clip),
        (CLIP_VIEW_TAB, shows_clip),
        (CLIP_FOOTAGE_TAB, shows_the_clip_view),
    ])
}
