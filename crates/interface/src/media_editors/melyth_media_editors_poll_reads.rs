use std::collections::HashMap;

use melyth_action_values::sequencer::strip::kind::StripKind;
use melyth_action_values::sequencer::strip::view::{PreviewChannels, PreviewDisplayMode, SequencerViewType};
use melyth_action_values::video_editing::clip_editor_kinds::{ClipEditorMode, ClipEditorViewType};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::media_editors::media_area_settings::PIVOT_PATH;
use crate::region::live_property::LiveProperty;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MediaPollFacts {
    Clip(ClipPollFacts),
    Sequencer(SequencerPollFacts),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipPollFacts {
    pub shows_a_clip: bool,
    pub shows_a_mask: bool,
    pub view_type: ClipEditorViewType,
    pub mode: ClipEditorMode,
    pub pivot: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SequencerPollFacts {
    pub view_type: SequencerViewType,
    pub display_mode: PreviewDisplayMode,
    pub has_scene: bool,
    pub has_sequence_editor: bool,
    pub active_strip: Option<StripKind>,
}

const UNSHOWN_CLIP_READS: [&str; 4] =
    ["MovieTrackingTracks.active", "MaskLayers.active", "MaskSplines.active", "MaskSplines.active_point"];
pub const DEVELOPER_EXTRAS_READ: &str = "PreferencesView.show_developer_ui";
const SPACE_TYPE_READ: &str = "Space.type";
const CLIP_SPACE: &str = "CLIP_EDITOR";
const SEQUENCER_SPACE: &str = "SEQUENCE_EDITOR";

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

pub fn display_mode_identifier(display_mode: PreviewDisplayMode) -> &'static str {
    match display_mode {
        PreviewDisplayMode::Image => "IMAGE",
        PreviewDisplayMode::Waveform => "WAVEFORM",
        PreviewDisplayMode::RgbParade => "RGB_PARADE",
        PreviewDisplayMode::VectorScope => "VECTOR_SCOPE",
        PreviewDisplayMode::Histogram => "HISTOGRAM",
    }
}

pub fn preview_channels_identifier(channels: PreviewChannels) -> &'static str {
    match channels {
        PreviewChannels::ColorAlpha => "COLOR_ALPHA",
        PreviewChannels::Color => "COLOR",
    }
}

fn clip_poll_reads(facts: &ClipPollFacts) -> Vec<(&'static str, ShownValue)> {
    let mut reads = vec![
        (SPACE_TYPE_READ, choice(CLIP_SPACE)),
        ("SpaceClipEditor.clip", ShownValue::Flag(facts.shows_a_clip)),
        ("SpaceClipEditor.mask", ShownValue::Flag(facts.shows_a_mask)),
        ("SpaceClipEditor.view", choice(clip_view_identifier(facts.view_type))),
        ("SpaceClipEditor.mode", choice(clip_mode_identifier(facts.mode))),
        (PIVOT_PATH, choice(facts.pivot)),
    ];

    reads.extend(UNSHOWN_CLIP_READS.map(|read| (read, ShownValue::Missing)));

    reads
}

fn sequencer_poll_reads(facts: &SequencerPollFacts) -> Vec<(&'static str, ShownValue)> {
    vec![
        (SPACE_TYPE_READ, choice(SEQUENCER_SPACE)),
        ("SpaceSequenceEditor.view_type", choice(sequencer_view_identifier(facts.view_type))),
        ("SpaceSequenceEditor.display_mode", choice(display_mode_identifier(facts.display_mode))),
        ("context.sequencer_scene", ShownValue::Flag(facts.has_scene)),
        ("Scene.sequence_editor", ShownValue::Flag(facts.has_sequence_editor)),
        ("context.active_strip", ShownValue::Flag(facts.active_strip.is_some())),
        ("Strip.type", facts.active_strip.map_or(ShownValue::Missing, |kind| choice(kind.identifier()))),
    ]
}

pub fn media_poll_reads(facts: &MediaPollFacts) -> Vec<(&'static str, ShownValue)> {
    match facts {
        MediaPollFacts::Clip(clip) => clip_poll_reads(clip),
        MediaPollFacts::Sequencer(sequencer) => sequencer_poll_reads(sequencer),
    }
}

pub fn insert_shown_reads(
    live: &mut HashMap<String, LiveProperty>,
    reads: impl IntoIterator<Item = (&'static str, ShownValue)>,
) {
    let unsettable = |shown: ShownValue| LiveProperty { value: shown, control: None, settable: false, arrives: None };

    live.extend(reads.into_iter().map(|(path, shown)| (path.to_owned(), unsettable(shown))));
}

pub fn insert_media_poll_reads(live: &mut HashMap<String, LiveProperty>, facts: &MediaPollFacts) {
    insert_shown_reads(live, media_poll_reads(facts));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown_at(facts: &MediaPollFacts, path: &str) -> Option<ShownValue> {
        media_poll_reads(facts).into_iter().find(|(read, _)| *read == path).map(|(_, shown)| shown)
    }

    #[test]
    fn a_sequencer_without_an_active_strip_shows_no_strip_type() {
        let empty = SequencerPollFacts {
            view_type: SequencerViewType::Preview,
            display_mode: PreviewDisplayMode::Waveform,
            has_scene: true,
            has_sequence_editor: true,
            active_strip: None,
        };
        let sound = SequencerPollFacts { active_strip: Some(StripKind::Sound), ..empty };

        assert_eq!(shown_at(&MediaPollFacts::Sequencer(empty), "Strip.type"), Some(ShownValue::Missing));
        assert_eq!(shown_at(&MediaPollFacts::Sequencer(empty), "context.active_strip"), Some(ShownValue::Flag(false)));
        assert_eq!(
            shown_at(&MediaPollFacts::Sequencer(sound), "Strip.type"),
            Some(ShownValue::Choice(StripKind::Sound.identifier().to_owned()))
        );
        assert_eq!(
            shown_at(&MediaPollFacts::Sequencer(sound), "SpaceSequenceEditor.view_type"),
            Some(ShownValue::Choice("PREVIEW".to_owned()))
        );
    }

    #[test]
    fn a_clip_editor_shows_its_own_mode_and_no_sequencer_values() {
        let facts = MediaPollFacts::Clip(ClipPollFacts {
            shows_a_clip: true,
            shows_a_mask: true,
            view_type: ClipEditorViewType::Graph,
            mode: ClipEditorMode::Mask,
            pivot: "CURSOR",
        });

        assert_eq!(shown_at(&facts, "SpaceClipEditor.mode"), Some(ShownValue::Choice("MASK".to_owned())));
        assert_eq!(shown_at(&facts, PIVOT_PATH), Some(ShownValue::Choice("CURSOR".to_owned())));
        assert_eq!(shown_at(&facts, "SpaceClipEditor.clip"), Some(ShownValue::Flag(true)));
        assert_eq!(shown_at(&facts, "SpaceClipEditor.mask"), Some(ShownValue::Flag(true)));
        assert_eq!(shown_at(&facts, "context.sequencer_scene"), None);
    }
}
