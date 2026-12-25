use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::io::export::property::{PropertyPath, PropertyValue};
use melyth_action_values::rigging::driver::node_socket::SocketType;
use melyth_action_values::rigging::node_tree::data::NodeTreeData;
use melyth_action_values::sequencer::strip::Strip;
use melyth_action_values::sequencer::strip::kind::StripKind;
use melyth_action_values::sequencer::strip::media::StripElement;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::region::live_property::LiveProperty;
use crate::region::path_key_quoting::quoted;

pub const ACTIVE_STRIP: &str = "scene.sequence_editor.active_strip";

const STRIP_INFO_PREFIX: &str = "strip_info.";
const ELEMENT_FILENAME: &str = "strip_info.filename";
const PAN_DEGREES: f64 = 90.0;
const SECONDS_PER_HOUR: f32 = 3600.0;
const SECONDS_PER_MINUTE: f32 = 60.0;
const UNKNOWN: &str = "Unknown";
const NO_SIZE: &str = "None";

pub fn active_strip_of(engine: &dyn SnapshotReads) -> Option<&Strip> {
    let editor = engine.sequence_editor()?;

    editor.strip(editor.active_strip?)
}

pub fn scene_frames_per_second(engine: &dyn SnapshotReads) -> f32 {
    let Some(timing) = engine.scene_timing() else { return 1.0 };

    if timing.fps_base > 0.0 { timing.fps as f32 / timing.fps_base } else { timing.fps as f32 }
}

fn current_frame(engine: &dyn SnapshotReads) -> i32 {
    engine.scene_timing().map_or(0, |timing| timing.frame_current)
}

fn shown_element_index(engine: &dyn SnapshotReads, strip: &Strip) -> Option<usize> {
    let index = match strip.kind {
        StripKind::Image => strip.frame_index_at(current_frame(engine) as f32, scene_frames_per_second(engine)),
        _ => 0.0,
    };
    let index = (index >= 0.0).then_some(index as usize)?;

    (index < strip.media.elements.len()).then_some(index)
}

pub fn strip_element_path(engine: &dyn SnapshotReads, path: &str) -> Option<String> {
    if path != ELEMENT_FILENAME {
        return None;
    }

    let index = shown_element_index(engine, active_strip_of(engine)?)?;

    Some(format!("{ACTIVE_STRIP}.elements[{index}].filename"))
}

pub fn read_property(engine: &dyn SnapshotReads, path: &str) -> Option<PropertyValue> {
    engine.property_reading(&PropertyPath::parse(path).ok()?)?.value
}

pub fn pointed_name(engine: &dyn SnapshotReads, field: &str) -> Option<String> {
    match read_property(engine, &format!("{ACTIVE_STRIP}.{field}"))? {
        PropertyValue::Text(name) | PropertyValue::Choice(name) if !name.is_empty() => Some(name),
        _ => None,
    }
}

fn whole_number(engine: &dyn SnapshotReads, path: &str) -> Option<i64> {
    match read_property(engine, path)? {
        PropertyValue::Int(whole) => Some(whole),
        _ => None,
    }
}

pub fn frame_timecode(frame: i32, frames_per_second: f32) -> String {
    let sign = if frame < 0 { "-" } else { "" };
    let frames = frame.unsigned_abs() as f32;
    let rate = frames_per_second.max(1.0);
    let hours = (frames / (SECONDS_PER_HOUR * rate)) as u32;
    let minutes = ((frames / (SECONDS_PER_MINUTE * rate)) % SECONDS_PER_MINUTE) as u32;
    let seconds = ((frames / rate) % SECONDS_PER_MINUTE) as u32;
    let left = (frames % rate) as u32;

    format!("{sign}{hours:02}:{minutes:02}:{seconds:02}:{left:02}")
}

pub fn frame_range_text(first: i64, last: i64) -> String {
    format!("{first}-{last} ({})", last - first + 1)
}

fn source_frame_range(engine: &dyn SnapshotReads, strip: &Strip) -> Option<String> {
    if let Some(wanted) = strip.mask {
        let masks = engine.masks();
        let mask = masks.into_iter().find(|mask| mask.id.0 == wanted)?;

        return Some(frame_range_text(i64::from(mask.frame_start), i64::from(mask.frame_end)));
    }

    let clip = format!("movieclips[\"{}\"]", quoted(&pointed_name(engine, "clip")?));
    let first = whole_number(engine, &format!("{clip}.frame_start"))?;
    let length = whole_number(engine, &format!("{clip}.frame_duration"))?;

    Some(frame_range_text(first, first + length))
}

fn resolution_text(element: Option<&StripElement>) -> String {
    element
        .filter(|found| found.original_width > 0 && found.original_height > 0)
        .map_or_else(|| NO_SIZE.to_owned(), |found| format!("{}x{}", found.original_width, found.original_height))
}

fn sample_rate_text(engine: &dyn SnapshotReads) -> String {
    pointed_name(engine, "sound")
        .and_then(|sound| whole_number(engine, &format!("sounds[\"{}\"].samplerate", quoted(&sound))))
        .filter(|rate| *rate > 0)
        .map_or_else(|| UNKNOWN.to_owned(), |rate| format!("{rate} Hz"))
}

pub fn shown_scene_path(engine: &dyn SnapshotReads, strip: &Strip) -> Option<String> {
    let scene = DataBlockKey { kind: DataBlockKind::Scene, id: strip.scene?.0 };

    Some(format!("scenes[\"{}\"]", quoted(&engine.data_block_name(scene)?)))
}

fn scene_frame_range(engine: &dyn SnapshotReads, strip: &Strip) -> Option<String> {
    let scene = shown_scene_path(engine, strip)?;
    let first = whole_number(engine, &format!("{scene}.frame_start"))?;
    let last = whole_number(engine, &format!("{scene}.frame_end"))?;

    Some(frame_range_text(first, last))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeGroupFaults {
    pub lacks_colors: bool,
    pub lacks_fade: bool,
    pub lacks_output: bool,
    pub output_differs: bool,
}

impl NodeGroupFaults {
    pub fn of_tree(tree: &NodeTreeData, input_count: usize) -> Self {
        let inputs = tree.interface.inputs();
        let outputs = tree.interface.outputs();
        let count = |wanted: SocketType| inputs.iter().filter(|socket| socket.socket_type == wanted).count();

        NodeGroupFaults {
            lacks_colors: count(SocketType::Rgba) < input_count,
            lacks_fade: count(SocketType::Value) == 0,
            lacks_output: outputs.is_empty(),
            output_differs: outputs.first().is_some_and(|socket| socket.socket_type != SocketType::Rgba),
        }
    }

    fn of_strip(engine: &dyn SnapshotReads, strip: &Strip) -> Self {
        let Some(name) = pointed_name(engine, "node_group") else { return NodeGroupFaults::default() };
        let trees = engine.node_trees();

        trees
            .into_iter()
            .find(|tree| tree.name == name)
            .map_or_else(NodeGroupFaults::default, |tree| NodeGroupFaults::of_tree(tree, strip.input_count()))
    }
}

fn strip_info_value(engine: &dyn SnapshotReads, field: &str) -> Option<ShownValue> {
    let strip = active_strip_of(engine)?;
    let rate = scene_frames_per_second(engine);
    let offset = current_frame(engine) - strip.left_handle();
    let element = shown_element_index(engine, strip).and_then(|index| strip.media.elements.get(index));
    let faults = || NodeGroupFaults::of_strip(engine, strip);

    Some(match field {
        "is_effect" => ShownValue::Flag(strip.is_effect()),
        "shows_element" => ShownValue::Flag(element.is_some()),
        "has_frame_rate" => ShownValue::Flag(element.is_some_and(|found| found.original_fps > 0.0)),
        "holds_playhead" => ShownValue::Flag(offset >= 0 && offset <= strip.right_handle(rate) - strip.left_handle()),
        "node_group_lacks_colors" => ShownValue::Flag(faults().lacks_colors),
        "node_group_lacks_fade" => ShownValue::Flag(faults().lacks_fade),
        "node_group_lacks_output" => ShownValue::Flag(faults().lacks_output),
        "node_group_output_differs" => ShownValue::Flag(faults().output_differs),
        "frame_range" => ShownValue::Text(source_frame_range(engine, strip)?),
        "scene_frame_range" => ShownValue::Text(scene_frame_range(engine, strip)?),
        "playhead_offset" => ShownValue::Text(format!("{}  {offset}", frame_timecode(offset, rate))),
        "pan_angle" => ShownValue::Text(format!("{:.2}°", f64::from(strip.pan) * PAN_DEGREES)),
        "sample_rate" => ShownValue::Text(sample_rate_text(engine)),
        "resolution" => ShownValue::Text(resolution_text(element)),
        "frame_rate" => ShownValue::Text(format!("{:.2}", element?.original_fps)),
        _ => return None,
    })
}

pub fn strip_info_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    let field = path.strip_prefix(STRIP_INFO_PREFIX)?;

    Some(LiveProperty {
        value: strip_info_value(engine, field).unwrap_or(ShownValue::Missing),
        control: None,
        settable: false,
        arrives: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_is_shown_as_hours_minutes_seconds_and_frames() {
        assert_eq!(frame_timecode(0, 24.0), "00:00:00:00");
        assert_eq!(frame_timecode(25, 24.0), "00:00:01:01");
        assert_eq!(frame_timecode(-90_000, 25.0), "-01:00:00:00");
    }

    #[test]
    fn a_range_counts_both_of_its_ends() {
        assert_eq!(frame_range_text(1, 250), "1-250 (250)");
    }

    #[test]
    fn an_unread_file_has_no_resolution() {
        let read = StripElement { original_width: 1920, original_height: 1080, ..StripElement::default() };

        assert_eq!(resolution_text(Some(&StripElement::default())), NO_SIZE);
        assert_eq!(resolution_text(Some(&read)), "1920x1080");
    }
}
