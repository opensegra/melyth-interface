use crate::animation_editors::animation_command::{AnimationEditorCommand, DragTarget};
use crate::animation_editors::canvas_gesture::moved_far;
use crate::animation_editors::editor_geometry::key_icon_side_points;
use crate::hit_path::region_event::KeyModifiers;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_action_values::animation_core_values::animation_channels::{AnimationEditorMode, ChannelFilter};

pub const TIMELINE_SUMMARY_CHANNEL: &str = "0";

pub fn timeline_mode_filter(only_selected: bool) -> ChannelFilter {
    ChannelFilter {
        mode: AnimationEditorMode::Timeline,
        only_selected,
        show_summary: true,
        summary_collapsed: false,
        ..ChannelFilter::default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimelineKeyPlace {
    pub point: RegionPoint,
    pub frame: f32,
    pub current_frame: f32,
    pub points_per_frame: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimelineKeyBox {
    pub start: RegionPoint,
    pub start_frame: f32,
    pub extend: bool,
    pub deselect: bool,
    pub click: Option<AnimationEditorCommand>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimelineKeyDrag {
    pub start: RegionPoint,
    pub start_frame: f32,
    pub click: Option<AnimationEditorCommand>,
    pub sent_frames: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimelineKeyPress {
    pub immediate: Vec<AnimationEditorCommand>,
    pub key_box: Option<TimelineKeyBox>,
    pub key_drag: Option<TimelineKeyDrag>,
}

pub fn threshold_frames_at(points_per_frame: f32) -> f32 {
    0.5 * key_icon_side_points() / points_per_frame.max(f32::EPSILON)
}

pub fn key_under(key_frames: &[f32], frame: f32, threshold_frames: f32) -> Option<f32> {
    key_frames
        .iter()
        .copied()
        .filter(|key_frame| (key_frame - frame).abs() <= threshold_frames)
        .min_by(|first, second| (first - frame).abs().total_cmp(&(second - frame).abs()))
}

pub fn timeline_key_press(modifiers: KeyModifiers, place: TimelineKeyPlace, key_frames: &[f32]) -> TimelineKeyPress {
    let extend = modifiers.shift;
    let column = modifiers.option;
    let held_control = modifiers.control || modifiers.command;
    let threshold_frames = threshold_frames_at(place.points_per_frame);
    let channel = TIMELINE_SUMMARY_CHANNEL.to_owned();

    if column && held_control {
        let command = AnimationEditorCommand::SelectChannelKeys { channel, extend };

        return TimelineKeyPress { immediate: vec![command], key_box: None, key_drag: None };
    }

    if held_control {
        let click = AnimationEditorCommand::SelectSideKeys { before: place.frame < place.current_frame, extend };
        let key_box =
            TimelineKeyBox { start: place.point, start_frame: place.frame, extend, deselect: true, click: Some(click) };

        return TimelineKeyPress { immediate: Vec::new(), key_box: Some(key_box), key_drag: None };
    }

    let hit = key_under(key_frames, place.frame, threshold_frames);
    let click = AnimationEditorCommand::ClickKeys {
        frame: hit.unwrap_or(place.frame),
        channel,
        threshold_frames,
        extend,
        column,
    };
    let key_box = hit.is_none().then_some(TimelineKeyBox {
        start: place.point,
        start_frame: place.frame,
        extend,
        deselect: false,
        click: None,
    });

    TimelineKeyPress { immediate: vec![click], key_box, key_drag: None }
}

pub fn timeline_plain_press(place: TimelineKeyPlace, keys: &[(f32, bool)]) -> TimelineKeyPress {
    let threshold_frames = threshold_frames_at(place.points_per_frame);
    let key_frames: Vec<f32> = keys.iter().map(|(frame, _)| *frame).collect();
    let Some(hit) = key_under(&key_frames, place.frame, threshold_frames) else {
        return timeline_key_press(KeyModifiers::default(), place, &key_frames);
    };

    let click = AnimationEditorCommand::ClickKeys {
        frame: hit,
        channel: TIMELINE_SUMMARY_CHANNEL.to_owned(),
        threshold_frames,
        extend: false,
        column: false,
    };
    let selected = keys.iter().any(|(frame, chosen)| *chosen && (frame - hit).abs() <= threshold_frames);
    let (immediate, on_release) = if selected { (Vec::new(), Some(click)) } else { (vec![click], None) };
    let key_drag =
        TimelineKeyDrag { start: place.point, start_frame: place.frame, click: on_release, sent_frames: None };

    TimelineKeyPress { immediate, key_box: None, key_drag: Some(key_drag) }
}

pub fn moved_key_drag(drag: &mut TimelineKeyDrag, point: RegionPoint, frame: f32) -> Vec<AnimationEditorCommand> {
    let frames = frame - drag.start_frame;
    let mut commands = Vec::new();

    match drag.sent_frames {
        None if !moved_far(drag.start, point) => return commands,
        None => commands.push(AnimationEditorCommand::StartDrag { target: DragTarget::Keys }),
        Some(sent) if sent == frames => return commands,
        Some(_) => {}
    }

    drag.sent_frames = Some(frames);
    commands.push(AnimationEditorCommand::UpdateDrag { frames, values: 0.0, precise: false });

    commands
}

pub fn finished_key_drag(drag: TimelineKeyDrag, cancelled: bool) -> Option<AnimationEditorCommand> {
    match drag.sent_frames {
        Some(_) => Some(AnimationEditorCommand::FinishDrag { cancelled }),
        None if cancelled => None,
        None => drag.click,
    }
}

pub fn finished_key_box(key_box: TimelineKeyBox, end: RegionPoint, end_frame: f32) -> Option<AnimationEditorCommand> {
    if !moved_far(key_box.start, end) {
        return key_box.click;
    }

    let frames = [key_box.start_frame.min(end_frame), key_box.start_frame.max(end_frame)];

    Some(AnimationEditorCommand::BoxSelectKeys {
        first_channel: TIMELINE_SUMMARY_CHANNEL.to_owned(),
        last_channel: TIMELINE_SUMMARY_CHANNEL.to_owned(),
        frames,
        extend: key_box.extend,
        deselect: key_box.deselect,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEYS: [f32; 2] = [10.0, 40.0];

    fn place_at(frame: f32) -> TimelineKeyPlace {
        let point = RegionPoint { x: frame * 4.0, y: 60.0 };

        TimelineKeyPlace { point, frame, current_frame: 20.0, points_per_frame: 4.0 }
    }

    fn held(shift: bool, option: bool, control: bool, command: bool) -> KeyModifiers {
        KeyModifiers { shift, option, control, command, ..KeyModifiers::default() }
    }

    #[test]
    fn the_timeline_mode_lists_the_summary_of_the_selected_objects_keys() {
        let filter = timeline_mode_filter(true);

        assert_eq!(filter.mode, AnimationEditorMode::Timeline);
        assert!(filter.show_summary && filter.only_selected && !filter.summary_collapsed);
    }

    #[test]
    fn alt_and_shift_presses_click_the_summary_keys_as_the_dope_sheet_rows_do() {
        for (modifiers, extend, column) in [
            (held(false, true, false, false), false, true),
            (held(true, false, false, false), true, false),
            (held(true, true, false, false), true, true),
        ] {
            let press = timeline_key_press(modifiers, place_at(10.5), &KEYS);

            assert_eq!(
                press.immediate,
                vec![AnimationEditorCommand::ClickKeys {
                    channel: TIMELINE_SUMMARY_CHANNEL.to_owned(),
                    frame: 10.0,
                    threshold_frames: threshold_frames_at(4.0),
                    extend,
                    column,
                }],
                "{modifiers:?}"
            );
            assert_eq!(press.key_box, None, "a press on a key starts no box: {modifiers:?}");
        }
    }

    #[test]
    fn alt_with_control_or_command_selects_every_key_of_the_summary_channel() {
        let held_rows = [held(false, true, true, false), held(false, true, false, true), held(true, true, true, false)];

        for modifiers in held_rows {
            let press = timeline_key_press(modifiers, place_at(30.0), &KEYS);

            assert_eq!(
                press.immediate,
                vec![AnimationEditorCommand::SelectChannelKeys {
                    channel: TIMELINE_SUMMARY_CHANNEL.to_owned(),
                    extend: modifiers.shift,
                }]
            );
        }
    }

    #[test]
    fn control_or_command_selects_one_side_of_the_frame_on_a_click_and_box_deselects_on_a_drag() {
        let held_rows =
            [held(false, false, true, false), held(false, false, false, true), held(true, false, true, false)];

        for modifiers in held_rows {
            let press = timeline_key_press(modifiers, place_at(5.0), &KEYS);
            let key_box = press.key_box.clone().unwrap_or_else(|| panic!("no box for {modifiers:?}"));

            assert!(press.immediate.is_empty());
            assert_eq!(
                finished_key_box(key_box.clone(), key_box.start, 5.0),
                Some(AnimationEditorCommand::SelectSideKeys { before: true, extend: modifiers.shift })
            );
            assert_eq!(
                finished_key_box(key_box, RegionPoint { x: 200.0, y: 60.0 }, 50.0),
                Some(AnimationEditorCommand::BoxSelectKeys {
                    first_channel: TIMELINE_SUMMARY_CHANNEL.to_owned(),
                    last_channel: TIMELINE_SUMMARY_CHANNEL.to_owned(),
                    frames: [5.0, 50.0],
                    extend: modifiers.shift,
                    deselect: true,
                })
            );
        }
    }

    #[test]
    fn a_shift_press_off_the_keys_clicks_and_a_shift_drag_box_extends() {
        let press = timeline_key_press(held(true, false, false, false), place_at(25.0), &KEYS);
        let key_box = press.key_box.unwrap_or_else(|| panic!("no box"));

        assert_eq!(press.immediate.len(), 1);
        assert_eq!(
            finished_key_box(key_box, RegionPoint { x: 0.0, y: 60.0 }, 0.0),
            Some(AnimationEditorCommand::BoxSelectKeys {
                first_channel: TIMELINE_SUMMARY_CHANNEL.to_owned(),
                last_channel: TIMELINE_SUMMARY_CHANNEL.to_owned(),
                frames: [0.0, 25.0],
                extend: true,
                deselect: false,
            })
        );
    }

    #[test]
    fn a_plain_press_on_an_unselected_key_selects_it_alone_and_a_drag_moves_the_keys() {
        let keys = [(10.0, false), (40.0, true)];
        let press = timeline_plain_press(place_at(10.0), &keys);

        assert!(matches!(
            press.immediate.as_slice(),
            [AnimationEditorCommand::ClickKeys { frame, extend: false, column: false, .. }] if *frame == 10.0
        ));

        let mut drag = press.key_drag.unwrap_or_else(|| panic!("a press on a key can drag it"));

        assert!(moved_key_drag(&mut drag, RegionPoint { x: 41.0, y: 60.0 }, 10.25).is_empty(), "inside the threshold");
        assert_eq!(
            moved_key_drag(&mut drag, RegionPoint { x: 60.0, y: 60.0 }, 15.0),
            vec![
                AnimationEditorCommand::StartDrag { target: DragTarget::Keys },
                AnimationEditorCommand::UpdateDrag { frames: 5.0, values: 0.0, precise: false },
            ]
        );
        assert_eq!(finished_key_drag(drag, false), Some(AnimationEditorCommand::FinishDrag { cancelled: false }));
    }

    #[test]
    fn a_plain_click_on_a_selected_key_keeps_the_selection_until_the_release_and_off_the_keys_deselects() {
        let keys = [(10.0, false), (40.0, true)];
        let press = timeline_plain_press(place_at(40.0), &keys);

        assert!(press.immediate.is_empty(), "the selected keys stay selected so a drag moves them all");

        let drag = press.key_drag.unwrap_or_else(|| panic!("a press on a key can drag it"));

        assert!(matches!(finished_key_drag(drag, false), Some(AnimationEditorCommand::ClickKeys { frame, .. }) if frame == 40.0));

        let empty = timeline_plain_press(place_at(25.0), &keys);

        assert!(matches!(empty.immediate.as_slice(), [AnimationEditorCommand::ClickKeys { extend: false, .. }]));
        assert!(empty.key_box.is_some() && empty.key_drag.is_none(), "a press off the keys boxes on a drag");
    }
}
