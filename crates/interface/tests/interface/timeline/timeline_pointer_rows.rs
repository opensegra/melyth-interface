use melyth_action_values::animation_core_values::key_operations::{KeyPart, KeySelection};
use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::actions_animation::animation_actions::AnimationAction;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::animation_editors::animation_command::AnimationEditorCommand;
use melyth_interface::animation_editors::animation_snapshot::MarkerFlag;
use melyth_interface::animation_editors::timeline_mode_keys::{TIMELINE_SUMMARY_CHANNEL, timeline_mode_filter};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{
    KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply,
};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::timeline::scene_markers::SceneMarkers;
use melyth_interface::timeline::timeline_operators::FRAME_CURRENT_PATH;
use melyth_interface::timeline::timeline_region::TimelineRegion;
use melyth_interface::timeline::timeline_snapshot::{MarkedKey, TimelineSnapshot};
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 160.0, scroll_y_points: 0.0 };
const SCRUB_Y: f32 = 36.0;
const KEYS_Y: f32 = 100.0;
const MARKERS_Y: f32 = 150.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn shown_timeline() -> Result<TimelineRegion, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font_bytes, 2.0)?;
    let mut region = TimelineRegion::new();

    region.adopt(TimelineSnapshot {
        current_frame: 1.0,
        frame_start: 1,
        frame_end: 250,
        ..TimelineSnapshot::default()
    });
    region.laid_out(&REGION_VIEW, &mut atlas);

    Ok(region)
}

fn pressed(button: LogicalPointerButton, modifiers: KeyModifiers, y: f32) -> RegionEvent {
    RegionEvent::PointerPressed { point: RegionPoint { x: 600.0, y }, button, modifiers, clicks: 1 }
}

fn frames_set(reply: &RegionReply) -> Vec<i64> {
    reply
        .commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::SetProperty { field, value: ShownValue::Whole(frame), .. }
                if field == FRAME_CURRENT_PATH =>
            {
                Some(*frame)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn a_shift_right_press_over_the_frames_changes_the_frame_as_the_dope_sheet_row_does() -> TestOutcome {
    let mut region = shown_timeline()?;
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };

    let reply = region.respond(&pressed(LogicalPointerButton::Secondary, shift, KEYS_Y));

    assert_eq!(frames_set(&reply).len(), 1, "{reply:?}");

    Ok(())
}

#[test]
fn only_an_unmodified_left_press_scrubs_as_the_time_scrub_row_says() -> TestOutcome {
    let mut region = shown_timeline()?;
    let held = [
        KeyModifiers { shift: true, ..KeyModifiers::default() },
        KeyModifiers { option: true, ..KeyModifiers::default() },
        KeyModifiers { control: true, ..KeyModifiers::default() },
        KeyModifiers { command: true, ..KeyModifiers::default() },
    ];

    for modifiers in held {
        let reply = region.respond(&pressed(LogicalPointerButton::Primary, modifiers, SCRUB_Y));

        assert!(frames_set(&reply).is_empty(), "{modifiers:?} scrubbed: {reply:?}");
    }

    let reply = region.respond(&pressed(LogicalPointerButton::Primary, KeyModifiers::default(), SCRUB_Y));

    assert_eq!(frames_set(&reply).len(), 1, "{reply:?}");

    Ok(())
}

fn keyed_timeline() -> Result<TimelineRegion, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font_bytes, 2.0)?;
    let mut region = TimelineRegion::new();

    region.adopt(TimelineSnapshot {
        current_frame: 120.0,
        frame_start: 1,
        frame_end: 250,
        key_frames: vec![MarkedKey { frame: 125.0, selected: false }],
        ..TimelineSnapshot::default()
    });
    region.laid_out(&REGION_VIEW, &mut atlas);

    Ok(region)
}

fn dope_sheet_commands(reply: &RegionReply) -> Vec<AnimationEditorCommand> {
    reply
        .commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation: PressedOperation::Animation(command) } => Some(command.clone()),
            _ => None,
        })
        .collect()
}

fn released(modifiers: KeyModifiers, x: f32) -> RegionEvent {
    RegionEvent::PointerReleased {
        point: RegionPoint { x, y: KEYS_Y },
        button: LogicalPointerButton::Primary,
        modifiers,
    }
}

#[test]
fn modified_left_presses_over_the_keys_run_the_dope_sheet_key_rows_in_timeline_mode() -> TestOutcome {
    let alt = KeyModifiers { option: true, ..KeyModifiers::default() };
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };
    let control_alt = KeyModifiers { control: true, option: true, ..KeyModifiers::default() };

    for (modifiers, expect_column) in [(alt, true), (shift, false)] {
        let mut region = keyed_timeline()?;
        let commands = dope_sheet_commands(&region.respond(&pressed(LogicalPointerButton::Primary, modifiers, KEYS_Y)));

        assert!(
            matches!(
                commands.as_slice(),
                [AnimationEditorCommand::ClickKeys { channel, column, extend, .. }]
                    if channel == TIMELINE_SUMMARY_CHANNEL && *column == expect_column && *extend == modifiers.shift
            ),
            "{modifiers:?}: {commands:?}"
        );
    }

    let mut region = keyed_timeline()?;
    let commands = dope_sheet_commands(&region.respond(&pressed(LogicalPointerButton::Primary, control_alt, KEYS_Y)));

    assert!(matches!(commands.as_slice(), [AnimationEditorCommand::SelectChannelKeys { .. }]), "{commands:?}");

    Ok(())
}

#[test]
fn a_control_click_selects_one_side_and_a_control_drag_box_deselects_in_timeline_mode() -> TestOutcome {
    let control = KeyModifiers { control: true, ..KeyModifiers::default() };
    let mut region = keyed_timeline()?;

    assert!(dope_sheet_commands(&region.respond(&pressed(LogicalPointerButton::Primary, control, KEYS_Y))).is_empty());

    let clicked = dope_sheet_commands(&region.respond(&released(control, 600.0)));

    assert!(matches!(clicked.as_slice(), [AnimationEditorCommand::SelectSideKeys { .. }]), "{clicked:?}");

    let mut region = keyed_timeline()?;

    region.respond(&pressed(LogicalPointerButton::Primary, control, KEYS_Y));
    region.respond(&RegionEvent::PointerMoved { point: RegionPoint { x: 700.0, y: KEYS_Y }, modifiers: control });

    let boxed = dope_sheet_commands(&region.respond(&released(control, 700.0)));

    assert!(matches!(boxed.as_slice(), [AnimationEditorCommand::BoxSelectKeys { deselect: true, .. }]), "{boxed:?}");

    Ok(())
}

#[test]
fn the_dope_sheet_s_timeline_mode_keeps_the_dope_sheet_s_key_operators() {
    let selection = KeySelection::Click {
        curves: Vec::new(),
        frame: 1.0,
        threshold_frames: 0.5,
        extend: false,
        column: false,
        part: KeyPart::Key,
    };
    let action = AnimationAction::SelectKeys { filter: timeline_mode_filter(true), selection };

    assert_eq!(action.operator_id(), Some(OperatorId::ACTION_CLICKSELECT.idname()));

    let side = AnimationAction::SelectKeys {
        filter: timeline_mode_filter(true),
        selection: KeySelection::Side { before: true, extend: false },
    };

    assert_eq!(side.operator_id(), Some(OperatorId::ACTION_SELECT_LEFTRIGHT.idname()));
}

fn marked_timeline() -> Result<TimelineRegion, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font_bytes, 2.0)?;
    let mut region = TimelineRegion::new();
    let marker = MarkerFlag { name: "Cut".to_owned(), frame: 125, selected: false, camera: None };

    region.adopt(TimelineSnapshot {
        current_frame: 1.0,
        frame_start: 1,
        frame_end: 250,
        markers: SceneMarkers { marks: vec![marker], locked: false },
        ..TimelineSnapshot::default()
    });
    region.laid_out(&REGION_VIEW, &mut atlas);

    Ok(region)
}

#[test]
fn a_press_in_the_marker_band_picks_a_marker_and_one_above_it_does_not() -> TestOutcome {
    let mut region = marked_timeline()?;
    let x = (125.0 - region.view_range().first) * region.points_per_frame();
    let press = |y: f32| RegionEvent::PointerPressed {
        point: RegionPoint { x, y },
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    };
    let picks_a_marker = |reply: &RegionReply| {
        reply.commands.iter().any(|command| {
            matches!(command, RegionCommand::RunOperator { operation: PressedOperation::MediaEditor(_) })
        })
    };

    assert!(!picks_a_marker(&region.respond(&press(KEYS_Y))));
    region.respond(&released(KeyModifiers::default(), x));
    assert!(!region.pointer_is_over_markers());
    assert!(picks_a_marker(&region.respond(&press(MARKERS_Y))));
    assert!(region.pointer_is_over_markers());

    Ok(())
}
