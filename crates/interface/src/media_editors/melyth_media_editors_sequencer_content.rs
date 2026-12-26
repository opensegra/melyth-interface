use crate::animation_editors::animation_snapshot::KeyKind;
use crate::media_editors::media_editor_snapshot::STRIP_TEXT_SEPARATOR;
use crate::media_editors::media_editor_snapshot::{SequencerChannel, SequencerStrip, ShownStripKind, StripColourTag};
use crate::media_editors::retiming_keys::{RetimingKeyShown, RetimingSegmentShown, StripRetiming};
use crate::region::path_key_quoting::quoted;
use crate::region::strip_tab_reading::{read_property, scene_frames_per_second};
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::sequencer::strip::SceneInput;
use melyth_action_values::sequencer::strip::Strip;
use melyth_action_values::sequencer::strip::StripColorTag;
use melyth_action_values::sequencer::strip::effect::EffectSettings;
use melyth_action_values::sequencer::strip::kind::StripKind as EngineStripKind;
use melyth_action_values::sequencer::strip::retiming_key::RetimingKey;
use melyth_action_values::sequencer::strip::sequence_editor::SequenceEditor;
use melyth_action_values::sequencer::strip::strip_drag::HandleLimits;
use melyth_action_values::sequencer::strip::timeline_channel::MAX_CHANNELS;
use melyth_action_values::sequencer::strip::timeline_channel::clamp_channel;
use melyth_engine_session::snapshot_reads::SnapshotReads;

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

fn strip_property(strip: &Strip, field: &str) -> String {
    format!("scene.sequence_editor.strips_all[\"{}\"].{field}", quoted(&strip.name))
}

fn text_at(engine: &dyn SnapshotReads, path: &str) -> Option<String> {
    match read_property(engine, path)? {
        PropertyValue::Text(text) | PropertyValue::Choice(text) if !text.is_empty() => Some(text),
        _ => None,
    }
}

fn scene_source(engine: &dyn SnapshotReads, strip: &Strip) -> Option<String> {
    let name_of = |kind: DataBlockKind, id: u64| engine.data_block_name(DataBlockKey { kind, id });
    let scene = name_of(DataBlockKind::Scene, strip.scene?.0)?;
    let camera = strip.scene_camera.and_then(|camera| name_of(DataBlockKind::Object, camera.0));
    let shown = camera.map_or_else(|| scene.clone(), |camera| format!("{scene} ({camera})"));

    match (&strip.scene_view_layer, strip.scene_input) {
        (Some(layer), SceneInput::Camera) => Some(format!("{shown}{STRIP_TEXT_SEPARATOR}{layer}")),
        _ => Some(shown),
    }
}

fn strip_source_text(engine: &dyn SnapshotReads, strip: &Strip) -> String {
    let source = match strip.kind {
        EngineStripKind::Image | EngineStripKind::Movie => strip.media.file_path_of(0),
        EngineStripKind::Sound | EngineStripKind::SoundHd => text_at(engine, &strip_property(strip, "sound"))
            .and_then(|sound| text_at(engine, &format!("sounds[\"{}\"].filepath", quoted(&sound)))),
        EngineStripKind::Multicam => Some(format!("Channel: {}", strip.multicam_source)),
        EngineStripKind::Text => match &strip.effect {
            EffectSettings::Text(text) => Some(text.text.clone()),
            _ => None,
        },
        EngineStripKind::Scene => scene_source(engine, strip),
        EngineStripKind::MovieClip => text_at(engine, &strip_property(strip, "clip")),
        EngineStripKind::Mask => text_at(engine, &strip_property(strip, "mask")),
        _ => None,
    };

    source.unwrap_or_default()
}

fn percent(speed: f32) -> String {
    format!("{}%", (speed * 100.0).round() as i32)
}

fn segment_speed(strip: &Strip, start: usize) -> String {
    if strip.retiming_keys[start].transition_in {
        let (before, after) = (strip.retiming_key_speed(start), strip.retiming_key_speed(start + 2));

        return format!("{} - {}", percent(before), percent(after));
    }

    percent(strip.retiming_key_speed(start + 1))
}

fn retiming_key_kind(key: &RetimingKey) -> KeyKind {
    if key.is_transition() {
        KeyKind::MovingHold
    } else if key.is_freeze_frame() {
        KeyKind::Breakdown
    } else {
        KeyKind::Keyframe
    }
}

fn strip_retiming(strip: &Strip, frames_per_second: f32) -> Option<StripRetiming> {
    if !strip.flags.show_retiming || !strip.allows_retiming() {
        return None;
    }

    let frame_of = |key: &RetimingKey| strip.retiming_key_frame(key.strip_frame_index, frames_per_second);
    let end_keys = strip
        .outer_retiming_frames(frames_per_second)
        .into_iter()
        .filter(|frame| strip.retiming_key_at_frame(*frame, frames_per_second).is_none())
        .map(|frame| RetimingKeyShown { frame, ..RetimingKeyShown::default() });
    let own_keys = strip.retiming_keys.iter().map(|key| RetimingKeyShown {
        frame: frame_of(key),
        kind: retiming_key_kind(key),
        selected: key.selected,
    });
    let segments = strip
        .retiming_keys
        .windows(2)
        .enumerate()
        .map(|(start, pair)| RetimingSegmentShown {
            from: frame_of(&pair[0]),
            to: frame_of(&pair[1]),
            selected: pair[0].selected || pair[1].selected,
            speed: segment_speed(strip, start),
        })
        .collect();

    Some(StripRetiming { keys: end_keys.chain(own_keys).collect(), segments })
}

fn drawn_strip(
    engine: &dyn SnapshotReads,
    editor: &SequenceEditor,
    strip: &Strip,
    frames_per_second: f32,
) -> SequencerStrip {
    let (kind, hue_offset_turns) = drawn_kind_and_hue_offset(strip.kind);
    let active_scene = engine.active_scene_id();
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
        takes_handles: !strip.is_effect_with_inputs(),
        left_handle_selected: strip.flags.left_handle_selected,
        right_handle_selected: strip.flags.right_handle_selected,
        active: editor.active_strip == Some(strip.id),
        muted: strip.flags.muted,
        locked: strip.flags.locked,
        source: strip_source_text(engine, strip),
        retiming: strip_retiming(strip, frames_per_second),
    }
}

pub fn drawn_strips(engine: &dyn SnapshotReads, editor: &SequenceEditor) -> Vec<SequencerStrip> {
    let frames_per_second = scene_frames_per_second(engine);

    editor.current_strips().iter().map(|strip| drawn_strip(engine, editor, strip, frames_per_second)).collect()
}

pub fn selected_handle_limits(engine: &dyn SnapshotReads) -> Option<HandleLimits> {
    let editor = engine.sequence_editor()?;
    let channels = &editor.current_channels().channels;
    let moved = editor.current_strips().iter().filter(|strip| {
        let in_locked_channel = channels.get(&strip.channel).is_some_and(|channel| channel.locked);

        strip.flags.selected && !strip.flags.locked && !in_locked_channel
    });

    Some(HandleLimits::of_strips(moved, scene_frames_per_second(engine)))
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
