use melyth_action_values::animation_core_values::marker_operations::MarkerOperation;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::video_editing::strip_select_kinds::{FrameSide, StripSelectOperation};
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::actions_sequencer::sequencer_action::SequencerAction;
use melyth_actions::actions_sequencer::sequencer_action_values::SplitSide;
use melyth_actions::actions_sequencer::sequencer_select_action::SequencerSelectAction;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_interface::animation_editors::animation_snapshot::MarkerFlag;
use melyth_interface::glyph_atlas::text_measure::TextMeasure;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::media_editors::media_editor_operators::{MediaEditorOperator, STRIP_CONTROL_PREFIX};
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{
    FrameTiming, MediaContent, MediaEditorSnapshot, SequencerStrip, ToolButton,
};
use melyth_interface::media_editors::sequencer_preview_snapshot::SequencerViewShown;
use melyth_interface::region::canvas_answer::CanvasAnswer;
use melyth_interface::timeline::playback_state::PlaybackState;
use melyth_interface::timeline::scene_markers::SceneMarkers;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::laid_out_media_region::{REGION_VIEW, TestOutcome, load_system_atlas, point, region_with, target};

const PLAIN: KeyModifiers =
    KeyModifiers { shift: false, control: false, option: false, command: false, numeric_pad: false };

fn one_selected_strip() -> MediaEditorSnapshot {
    let strip = SequencerStrip {
        id: "7".to_owned(),
        name: "Shot".to_owned(),
        channel: 2,
        frame_start: 1.0,
        frame_end: 151.0,
        selected: true,
        takes_handles: true,
        ..SequencerStrip::default()
    };
    let tool = |title: &str| ToolButton { title: title.to_owned(), icon: "DOT".to_owned(), arrives: None };

    MediaEditorSnapshot {
        tools: vec![tool("Select Box"), tool("Blade"), tool("Slip")],
        content: MediaContent::Sequencer {
            timing: FrameTiming { current_frame: 1.0, ..FrameTiming::default() },
            playback: PlaybackState::default(),
            strips: vec![strip].into(),
            channels: Vec::new(),
            channel_edits_arrive: None,
            view: SequencerViewShown::Timeline,
            preview: None,
        },
        ..MediaEditorSnapshot::default()
    }
}

fn sent(region: &mut MediaEditorRegion, event: &RegionEvent) -> Vec<Action> {
    region
        .respond(event)
        .commands
        .into_iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator {
                operation: PressedOperation::MediaEditor(MediaEditorOperator::EditCanvas { action }),
            } => Some(*action),
            _ => None,
        })
        .collect()
}

fn pressed(at: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button: LogicalPointerButton::Primary, modifiers, clicks: 1 }
}

fn moved(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point: at, modifiers: PLAIN }
}

fn released(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point: at, button: LogicalPointerButton::Primary, modifiers: PLAIN }
}

fn key(name: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers: PLAIN }
}

fn strip_rect(region: &mut MediaEditorRegion, atlas: &mut TextMeasure) -> Option<PointRect> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    target(&laid.hits.targets, &format!("{STRIP_CONTROL_PREFIX}7")).map(|target| target.rect)
}

fn choose_tool(region: &mut MediaEditorRegion, atlas: &mut TextMeasure, title: &str) -> Option<()> {
    let button = target(&region.laid_out(&REGION_VIEW, atlas).hits.targets, &format!("tool.{title}"))?.rect;
    let middle = point(button.x + 0.5 * button.width, button.y + 0.5 * button.height);

    region.respond(&pressed(middle, PLAIN));
    region.respond(&released(middle));
    region.laid_out(&REGION_VIEW, atlas);

    Some(())
}

fn middle_of(rect: PointRect) -> RegionPoint {
    point(rect.x + 0.5 * rect.width, rect.y + 0.5 * rect.height)
}

#[test]
fn a_drag_from_empty_rows_boxes_strips_in_the_mode_of_its_modifier() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let adds = KeyModifiers { shift: true, ..PLAIN };
    let takes = KeyModifiers { control: true, ..PLAIN };

    for (modifiers, wanted) in
        [(PLAIN, StripSelectOperation::Set), (adds, StripSelectOperation::Add), (takes, StripSelectOperation::Subtract)]
    {
        let mut region = region_with(one_selected_strip(), &mut atlas);
        let strip = strip_rect(&mut region, &mut atlas).ok_or("no strip")?;
        let below = point(strip.x + 20.0, strip.max_y() + 8.0);

        region.respond(&pressed(below, modifiers));
        region.respond(&moved(middle_of(strip)));

        let boxed = sent(&mut region, &released(middle_of(strip)));

        assert!(
            matches!(
                boxed[..],
                [Action::SequencerSelect(SequencerSelectAction::SelectBox { ymin, ymax, mode: Some(mode), .. })]
                    if mode == wanted && ymin < 2.0 && ymax > 2.0
            ),
            "{boxed:?}"
        );
    }

    Ok(())
}

#[test]
fn control_on_a_strip_takes_its_time_and_a_click_ends_on_one_side_of_the_frame() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_selected_strip(), &mut atlas);
    let strip = strip_rect(&mut region, &mut atlas).ok_or("no strip")?;
    let linked = sent(&mut region, &pressed(middle_of(strip), KeyModifiers { control: true, ..PLAIN }));
    let side = sent(&mut region, &released(middle_of(strip)));

    assert!(matches!(
        &linked[..],
        [Action::SequencerSelect(SequencerSelectAction::Select { strip: Some(name), linked_time: Some(true), .. })]
            if name == "Shot"
    ));
    assert!(matches!(
        side[..],
        [Action::SequencerSelect(SequencerSelectAction::Select {
            strip: None,
            side_of_frame: Some(true),
            pointer_frame: Some(_),
            ..
        })]
    ));

    Ok(())
}

#[test]
fn the_blade_cuts_the_strip_under_the_pointer_and_only_there() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_selected_strip(), &mut atlas);

    choose_tool(&mut region, &mut atlas, "Blade").ok_or("no blade")?;

    let strip = strip_rect(&mut region, &mut atlas).ok_or("no strip")?;

    region.respond(&pressed(middle_of(strip), PLAIN));

    let cut = sent(&mut region, &released(middle_of(strip)));
    let beside = point(middle_of(strip).x, strip.max_y() + 8.0);

    region.respond(&pressed(beside, PLAIN));

    assert!(matches!(
        cut[..],
        [Action::Sequencer(SequencerAction::Split {
            channel: Some(2),
            side: Some(SplitSide::NoChange),
            use_cursor_position: Some(true),
            ..
        })]
    ));
    assert!(sent(&mut region, &released(beside)).is_empty());

    Ok(())
}

#[test]
fn slipping_with_the_tool_is_one_gesture_measured_from_the_press() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_selected_strip(), &mut atlas);

    choose_tool(&mut region, &mut atlas, "Slip").ok_or("no slip")?;

    let strip = strip_rect(&mut region, &mut atlas).ok_or("no strip")?;
    let start = middle_of(strip);
    let ten_frames = 10.0 * region.points_per_frame();

    region.respond(&pressed(start, PLAIN));

    let first = sent(&mut region, &moved(point(start.x + ten_frames, start.y)));
    let second = sent(&mut region, &moved(point(start.x + 2.0 * ten_frames, start.y)));
    let ended = sent(&mut region, &released(point(start.x + 2.0 * ten_frames, start.y)));

    assert!(matches!(
        &first[..],
        [
            Action::Interface(InterfaceAction::BeginGesture { .. }),
            Action::Sequencer(SequencerAction::Slip { offset: Some(offset), strip: Some(name), gesture: Some(_), .. })
        ] if (offset - 10.0).abs() < 0.01 && name == "Shot"
    ));
    assert!(matches!(
        second[..],
        [Action::Sequencer(SequencerAction::Slip { offset: Some(offset), .. })] if (offset - 20.0).abs() < 0.01
    ));
    assert!(matches!(ended[..], [Action::Interface(InterfaceAction::EndGesture { cancel: false, .. })]));

    Ok(())
}

#[test]
fn a_slide_takes_typed_frames_and_escape_moves_nothing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_selected_strip(), &mut atlas);
    let strip = strip_rect(&mut region, &mut atlas).ok_or("no strip")?;
    let slides = OperatorId::TRANSFORM_SEQ_SLIDE;

    region.respond(&moved(middle_of(strip)));
    assert_eq!(region.answer_strip_operator(slides, &OperatorChoice::NONE), Some(CanvasAnswer::Taken));
    assert!(region.holds_keys());

    for name in ["1", "2", "-"] {
        region.respond(&key(name));
    }

    assert_eq!(
        sent(&mut region, &key("return")),
        [Action::Sequencer(SequencerAction::StripsMove { frames: Some(-12), channels: Some(0), extend_side: None })]
    );

    region.answer_strip_operator(slides, &OperatorChoice::NONE);
    region.respond(&key("4"));

    assert!(sent(&mut region, &key("escape")).is_empty());
    assert!(!region.holds_keys());

    Ok(())
}

#[test]
fn extend_takes_the_side_of_the_frame_the_pointer_is_on() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_selected_strip(), &mut atlas);
    let strip = strip_rect(&mut region, &mut atlas).ok_or("no strip")?;
    let extends = OperatorChoice::of_word(ChoiceWord::TimeExtend);

    region.respond(&moved(middle_of(strip)));
    region.answer_strip_operator(OperatorId::TRANSFORM_TRANSFORM, &extends);
    region.respond(&key("5"));

    assert_eq!(
        sent(&mut region, &key("return")),
        [Action::Sequencer(SequencerAction::StripsMove {
            frames: Some(5),
            channels: Some(0),
            extend_side: Some(FrameSide::Right),
        })]
    );

    Ok(())
}

#[test]
fn a_cancelled_duplicate_still_leaves_its_copies() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_selected_strip(), &mut atlas);

    region.answer_strip_operator(OperatorId::SEQUENCER_DUPLICATE_MOVE, &OperatorChoice::NONE);
    region.respond(&key("9"));

    assert_eq!(
        sent(&mut region, &key("escape")),
        [Action::Sequencer(SequencerAction::DuplicateMove { frames: Some(0), channels: Some(0) })]
    );

    Ok(())
}

#[test]
fn a_box_from_the_key_waits_for_its_drag_and_keeps_the_handles_word() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_selected_strip(), &mut atlas);
    let strip = strip_rect(&mut region, &mut atlas).ok_or("no strip")?;
    let with_handles = OperatorChoice::of_word(ChoiceWord::IncludeHandles);

    region.answer_strip_operator(OperatorId::SEQUENCER_SELECT_BOX, &with_handles);
    region.respond(&pressed(middle_of(strip), PLAIN));
    region.respond(&moved(point(strip.max_x() + 4.0, strip.max_y())));

    let boxed = sent(&mut region, &released(point(strip.max_x() + 4.0, strip.max_y())));

    assert!(matches!(
        boxed[..],
        [Action::SequencerSelect(SequencerSelectAction::SelectBox { include_handles: Some(true), .. })]
    ));

    Ok(())
}

fn marked_strips() -> MediaEditorSnapshot {
    let marker =
        |name: &str, frame: i32, selected: bool| MarkerFlag { name: name.to_owned(), frame, selected, camera: None };
    let marks = vec![marker("In", 20, false), marker("Out", 60, true)];

    MediaEditorSnapshot { markers: SceneMarkers { marks, locked: false }, ..one_selected_strip() }
}

fn over_marker(region: &MediaEditorRegion, strip: PointRect, frame: f32) -> RegionPoint {
    let frames = region.view_range();

    point(strip.x + (frame - frames.first.max(1.0)) * region.points_per_frame(), REGION_VIEW.height_points - 12.0)
}

fn marker_edits(region: &mut MediaEditorRegion, event: &RegionEvent) -> Vec<MarkerOperation> {
    sent(region, event)
        .into_iter()
        .filter_map(|action| match action {
            Action::Animation(AnimationAction::EditMarkers { operation, pose_markers_of: None }) => Some(operation),
            _ => None,
        })
        .collect()
}

#[test]
fn a_press_in_the_marker_band_selects_a_marker_and_a_drag_moves_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(marked_strips(), &mut atlas);
    let strip = strip_rect(&mut region, &mut atlas).ok_or("no strip")?;
    let at = over_marker(&region, strip, 20.0);

    assert_eq!(
        marker_edits(&mut region, &pressed(at, PLAIN)),
        [MarkerOperation::Select { frame: Some(20), extend: false, camera: false }]
    );

    let dragged = region.respond(&moved(point(at.x + 8.0, at.y))).commands;

    assert!(
        matches!(
            &dragged[..],
            [RegionCommand::RunOperator {
                operation: PressedOperation::Operator { operator: OperatorId::MARKER_MOVE, choice }
            }] if *choice == OperatorChoice::of_word(ChoiceWord::Tweak)
        ),
        "{dragged:?}"
    );

    Ok(())
}

#[test]
fn a_drag_over_an_empty_part_of_the_band_boxes_the_markers_it_passes() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(marked_strips(), &mut atlas);
    let strip = strip_rect(&mut region, &mut atlas).ok_or("no strip")?;
    let (start, end) = (over_marker(&region, strip, 35.5), over_marker(&region, strip, 65.5));

    assert!(marker_edits(&mut region, &pressed(start, PLAIN)).is_empty());
    region.respond(&moved(end));
    assert!(matches!(
        marker_edits(&mut region, &released(end))[..],
        [MarkerOperation::SelectBox { frames: [36, 65], extend: false, deselect: false }]
    ));

    Ok(())
}

#[test]
fn the_markers_keymap_waits_for_the_pointer_over_a_band_with_markers() -> TestOutcome {
    let mut atlas = load_system_atlas()?;

    for (snapshot, over_band) in [(marked_strips(), true), (one_selected_strip(), false)] {
        let mut region = region_with(snapshot, &mut atlas);
        let strip = strip_rect(&mut region, &mut atlas).ok_or("no strip")?;
        let low = point(middle_of(strip).x, REGION_VIEW.height_points - 12.0);

        region.respond(&moved(middle_of(strip)));
        assert!(!region.pointer_is_over_markers());
        region.respond(&moved(low));
        assert_eq!(region.pointer_is_over_markers(), over_band);
        assert_eq!(region.arm_marker_box(), over_band);
        assert_eq!(region.holds_keys(), over_band);
    }

    Ok(())
}
