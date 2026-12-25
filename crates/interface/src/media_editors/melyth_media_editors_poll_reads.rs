use std::collections::HashMap;

use melyth_action_values::sequencer::strip::view::{PreviewDisplayMode, SequencerViewType};
use melyth_action_values::video_editing::clip_editor_kinds::{ClipEditorMode, ClipEditorViewType};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

use crate::media_editors::melyth_media_editors_sequencer_content::sequence_editor_of;
use crate::media_editors::melyth_media_editors_sidebar::shows_the_editors_clip;
use crate::region::live_property::LiveProperty;

const UNSHOWN_CLIP_READS: [&str; 6] = [
    "SpaceClipEditor.pivot_point",
    "SpaceClipEditor.mask",
    "MovieTrackingTracks.active",
    "MaskLayers.active",
    "MaskSplines.active",
    "MaskSplines.active_point",
];
const UNSHOWN_SEQUENCER_READS: [&str; 2] = ["context.annotation_data_owner", "context.active_annotation_layer"];

fn choice(text: &str) -> ShownValue {
    ShownValue::Choice(text.to_owned())
}

fn clip_view_identifier(view_type: ClipEditorViewType) -> &'static str {
    match view_type {
        ClipEditorViewType::Clip => "CLIP",
        ClipEditorViewType::Graph => "GRAPH",
        ClipEditorViewType::DopeSheet => "DOPESHEET",
    }
}

fn clip_mode_identifier(mode: ClipEditorMode) -> &'static str {
    match mode {
        ClipEditorMode::Tracking => "TRACKING",
        ClipEditorMode::Mask => "MASK",
    }
}

fn sequencer_view_identifier(view_type: SequencerViewType) -> &'static str {
    match view_type {
        SequencerViewType::Sequencer => "SEQUENCER",
        SequencerViewType::Preview => "PREVIEW",
        SequencerViewType::SequencerPreview => "SEQUENCER_PREVIEW",
    }
}

fn display_mode_identifier(display_mode: PreviewDisplayMode) -> &'static str {
    match display_mode {
        PreviewDisplayMode::Image => "IMAGE",
        PreviewDisplayMode::Waveform => "WAVEFORM",
        PreviewDisplayMode::RgbParade => "RGB_PARADE",
        PreviewDisplayMode::VectorScope => "VECTOR_SCOPE",
        PreviewDisplayMode::Histogram => "HISTOGRAM",
    }
}

fn clip_poll_reads(engine: &EngineSnapshot) -> Vec<(&'static str, ShownValue)> {
    let clip_editor = &engine.view().clip_editor;
    let mut reads = vec![
        ("SpaceClipEditor.clip", ShownValue::Flag(shows_the_editors_clip(engine))),
        ("SpaceClipEditor.view", choice(clip_view_identifier(clip_editor.view_type))),
        ("SpaceClipEditor.mode", choice(clip_mode_identifier(clip_editor.mode))),
    ];

    reads.extend(UNSHOWN_CLIP_READS.map(|read| (read, ShownValue::Missing)));

    reads
}

fn sequencer_poll_reads(engine: &EngineSnapshot) -> Vec<(&'static str, ShownValue)> {
    let editor = sequence_editor_of(engine);
    let view = editor.map_or_else(Default::default, |editor| editor.view);
    let active_strip = editor.and_then(|editor| editor.active_strip.and_then(|id| editor.strips.by_id(id)));
    let mut reads = vec![
        ("SpaceSequenceEditor.view_type", choice(sequencer_view_identifier(view.view_type))),
        ("SpaceSequenceEditor.display_mode", choice(display_mode_identifier(view.display_mode))),
        ("context.sequencer_scene", ShownValue::Flag(engine.project().active_scene().is_some())),
        ("Scene.sequence_editor", ShownValue::Flag(editor.is_some())),
        ("context.active_strip", ShownValue::Flag(active_strip.is_some())),
        ("Strip.type", active_strip.map_or(ShownValue::Missing, |strip| choice(strip.kind.identifier()))),
    ];

    reads.extend(UNSHOWN_SEQUENCER_READS.map(|read| (read, ShownValue::Missing)));

    reads
}

pub fn media_poll_reads(engine: &EngineSnapshot, editor: OtherEditor) -> Vec<(&'static str, ShownValue)> {
    match editor {
        OtherEditor::Clip => clip_poll_reads(engine),
        _ => sequencer_poll_reads(engine),
    }
}

pub fn insert_media_poll_reads(live: &mut HashMap<String, LiveProperty>, engine: &EngineSnapshot, editor: OtherEditor) {
    let unsettable = |shown: ShownValue| LiveProperty { value: shown, control: None, settable: false, arrives: None };

    live.extend(media_poll_reads(engine, editor).into_iter().map(|(path, shown)| (path.to_owned(), unsettable(shown))));
}
