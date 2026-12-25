use crate::media_editors::media_editor_snapshot::{SequencerChannel, SequencerStrip, ShownStripKind, StripColourTag};
use melyth_action_values::sequencer::strip::Strip;
use melyth_action_values::sequencer::strip::StripColorTag;
use melyth_action_values::sequencer::strip::kind::StripKind as EngineStripKind;
use melyth_action_values::sequencer::strip::sequence_editor::SequenceEditor;
use melyth_action_values::sequencer::strip::timeline_channel::MAX_CHANNELS;
use melyth_action_values::sequencer::strip::timeline_channel::clamp_channel;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_video_editing_core::sequencer_strip_core::sequence_editor::SequenceEditorRules;

pub fn sequence_editor_of(engine: &(impl EngineReads + ?Sized)) -> Option<&SequenceEditor> {
    engine.project().active_scene()?.sequence_editor.as_ref()
}

fn scene_frames_per_second(engine: &(impl EngineReads + ?Sized)) -> f32 {
    let Some(scene) = engine.project().scenes().get(engine.project().active_scene_index()) else { return 1.0 };

    let timing = &scene.timing;

    if timing.fps_base > 0.0 { timing.fps as f32 / timing.fps_base } else { timing.fps as f32 }
}

fn drawn_kind_and_hue_offset(kind: EngineStripKind) -> (ShownStripKind, f32) {
    match kind {
        EngineStripKind::Image => (ShownStripKind::Image, 0.0),
        EngineStripKind::Meta => (ShownStripKind::Meta, 0.0),
        EngineStripKind::Scene => (ShownStripKind::Scene, 0.0),
        EngineStripKind::Movie => (ShownStripKind::Movie, 0.0),
        EngineStripKind::Sound | EngineStripKind::SoundHd => (ShownStripKind::Sound, 0.0),
        EngineStripKind::MovieClip => (ShownStripKind::MovieClip, 0.0),
        EngineStripKind::Mask => (ShownStripKind::Mask, 0.0),
        EngineStripKind::Cross => (ShownStripKind::Transition, 0.0),
        EngineStripKind::GammaCross => (ShownStripKind::Transition, 0.03),
        EngineStripKind::Wipe => (ShownStripKind::Transition, 0.06),
        EngineStripKind::Compositor => (ShownStripKind::Transition, -0.03),
        EngineStripKind::Add => (ShownStripKind::Effect, 0.09),
        EngineStripKind::Subtract => (ShownStripKind::Effect, 0.03),
        EngineStripKind::Multiply => (ShownStripKind::Effect, 0.06),
        EngineStripKind::AlphaOver | EngineStripKind::OverDrop => (ShownStripKind::Effect, 0.16),
        EngineStripKind::AlphaUnder => (ShownStripKind::Effect, 0.19),
        EngineStripKind::ColorMix => (ShownStripKind::Effect, 0.25),
        EngineStripKind::GaussianBlur => (ShownStripKind::Effect, 0.31),
        EngineStripKind::Glow => (ShownStripKind::Effect, 0.34),
        EngineStripKind::Speed => (ShownStripKind::Effect, 0.72),
        EngineStripKind::Multicam => (ShownStripKind::Effect, 0.85),
        EngineStripKind::Adjustment => (ShownStripKind::Effect, 0.89),
        EngineStripKind::Transform => (ShownStripKind::Effect, 0.0),
        EngineStripKind::Color => (ShownStripKind::Colour, 0.0),
        EngineStripKind::Text => (ShownStripKind::Text, 0.0),
    }
}

fn drawn_colour_tag(tag: StripColorTag) -> StripColourTag {
    match tag {
        StripColorTag::None => StripColourTag::None,
        StripColorTag::Color01 => StripColourTag::Colour01,
        StripColorTag::Color02 => StripColourTag::Colour02,
        StripColorTag::Color03 => StripColourTag::Colour03,
        StripColorTag::Color04 => StripColourTag::Colour04,
        StripColorTag::Color05 => StripColourTag::Colour05,
        StripColorTag::Color06 => StripColourTag::Colour06,
        StripColorTag::Color07 => StripColourTag::Colour07,
        StripColorTag::Color08 => StripColourTag::Colour08,
        StripColorTag::Color09 => StripColourTag::Colour09,
    }
}

fn drawn_strip(
    engine: &(impl EngineReads + ?Sized),
    editor: &SequenceEditor,
    strip: &Strip,
    frames_per_second: f32,
) -> SequencerStrip {
    let (kind, hue_offset_turns) = drawn_kind_and_hue_offset(strip.kind);
    let active_scene = engine.project().scenes().get(engine.project().active_scene_index()).map(|scene| scene.id);
    let shows_the_current_scene =
        strip.kind == EngineStripKind::Scene && strip.scene.is_some() && strip.scene == active_scene;

    SequencerStrip {
        id: strip.id.0.to_string(),
        name: strip.name.clone(),
        kind,
        colour_tag: drawn_colour_tag(strip.color_tag),
        hue_offset_turns,
        shows_the_current_scene,
        channel: clamp_channel(strip.channel) as u32,
        frame_start: strip.left_handle() as f32,
        frame_end: strip.right_handle(frames_per_second) as f32,
        selected: strip.flags.selected,
        active: editor.active_strip == Some(strip.id),
        muted: strip.flags.muted,
        locked: strip.flags.locked,
    }
}

pub fn drawn_strips(engine: &(impl EngineReads + ?Sized), editor: &SequenceEditor) -> Vec<SequencerStrip> {
    let frames_per_second = scene_frames_per_second(engine);

    editor.current_strips().iter().map(|strip| drawn_strip(engine, editor, strip, frames_per_second)).collect()
}

pub fn drawn_channels(editor: &SequenceEditor) -> Vec<SequencerChannel> {
    let table = editor.current_channels();

    table
        .channels
        .iter()
        .filter(|(index, _)| **index >= 1 && **index <= MAX_CHANNELS)
        .map(|(index, channel)| SequencerChannel {
            index: *index as u32,
            name: table.name_of(*index),
            muted: channel.muted,
            locked: channel.locked,
        })
        .collect()
}

pub fn strip_named_by_id(editor: &SequenceEditor, drawn_id: &str) -> Option<String> {
    let wanted = drawn_id.parse::<u64>().ok()?;

    editor.current_strips().iter().find(|strip| strip.id.0 == wanted).map(|strip| strip.name.clone())
}
