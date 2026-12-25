use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::animation_editors::animation_command::AnimationEditorCommand;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editor_paths::FRAME_CURRENT_PATH;
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, FrameRange};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 400.0, scroll_y_points: 0.0 };
const BODY_POINT: RegionPoint = RegionPoint { x: 700.0, y: 250.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn empty_region(
    editor: AnimationEditorKind,
) -> Result<(AnimationEditorsRegion, GlyphAtlas), Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font_bytes, 2.0)?;
    let mut region = AnimationEditorsRegion::new(editor, "area.1");
    let snapshot = AnimationEditorsSnapshot {
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..AnimationEditorsSnapshot::default()
    };

    region.adopt(snapshot);
    region.respond(&RegionEvent::Resized { width_points: 1200.0, height_points: 400.0, pixels_per_point: 2.0 });
    region.laid_out(&REGION_VIEW, &mut atlas);

    Ok((region, atlas))
}

fn modifiers(shift: bool, control: bool, option: bool, command: bool) -> KeyModifiers {
    KeyModifiers { shift, control, option, command, numeric_pad: false }
}

fn gesture_commands(
    region: &mut AnimationEditorsRegion,
    atlas: &mut GlyphAtlas,
    button: LogicalPointerButton,
    held: KeyModifiers,
    dragged: bool,
) -> Vec<RegionCommand> {
    let end = if dragged { RegionPoint { x: BODY_POINT.x + 30.0, y: BODY_POINT.y - 20.0 } } else { BODY_POINT };
    let events = [
        RegionEvent::PointerPressed { point: BODY_POINT, button, modifiers: held, clicks: 1 },
        RegionEvent::PointerMoved { point: end, modifiers: held },
        RegionEvent::PointerReleased { point: end, button, modifiers: held },
    ];
    let mut commands = Vec::new();

    for event in &events {
        commands.extend(region.respond(event).commands);
        region.laid_out(&REGION_VIEW, atlas);
    }

    commands
}

fn frames_set(commands: &[RegionCommand]) -> Vec<i64> {
    commands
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
fn a_graph_without_visible_keyframes_runs_no_selection_or_insert_gesture() -> TestOutcome {
    for editor in [AnimationEditorKind::Graph, AnimationEditorKind::Drivers] {
        let (mut region, mut atlas) = empty_region(editor)?;
        let presses = [
            (LogicalPointerButton::Primary, modifiers(false, false, false, false), false),
            (LogicalPointerButton::Primary, modifiers(false, false, true, false), false),
            (LogicalPointerButton::Primary, modifiers(false, false, true, true), false),
            (LogicalPointerButton::Primary, modifiers(false, true, false, false), false),
            (LogicalPointerButton::Primary, modifiers(false, false, false, false), true),
            (LogicalPointerButton::Primary, modifiers(false, true, false, false), true),
            (LogicalPointerButton::Secondary, modifiers(false, true, false, false), true),
            (LogicalPointerButton::Secondary, modifiers(true, false, false, true), true),
            (LogicalPointerButton::Secondary, modifiers(false, false, false, true), false),
            (LogicalPointerButton::Secondary, modifiers(true, false, false, true), false),
        ];

        for (button, held, dragged) in presses {
            let commands = gesture_commands(&mut region, &mut atlas, button, held, dragged);

            assert!(commands.is_empty(), "{editor:?} {button:?} {held:?} drag {dragged} ran {commands:?}");
        }
    }

    Ok(())
}

#[test]
fn a_shift_right_press_changes_the_frame_in_the_nla_editor_as_in_the_dope_sheet() -> TestOutcome {
    for editor in [AnimationEditorKind::NonlinearAnimation, AnimationEditorKind::DopeSheet] {
        let (mut region, mut atlas) = empty_region(editor)?;
        let commands = gesture_commands(
            &mut region,
            &mut atlas,
            LogicalPointerButton::Secondary,
            modifiers(true, false, false, false),
            false,
        );

        assert_eq!(frames_set(&commands).len(), 1, "{editor:?} ran {commands:?}");
    }

    Ok(())
}

#[test]
fn a_control_or_command_click_in_the_nla_editor_selects_the_strips_on_one_side_of_the_frame() -> TestOutcome {
    for held in [
        modifiers(false, true, false, false),
        modifiers(false, false, false, true),
        modifiers(true, true, false, false),
    ] {
        let (mut region, mut atlas) = empty_region(AnimationEditorKind::NonlinearAnimation)?;
        let commands = gesture_commands(&mut region, &mut atlas, LogicalPointerButton::Primary, held, false);
        let sides: Vec<&AnimationEditorCommand> = commands
            .iter()
            .filter_map(|command| match command {
                RegionCommand::RunOperator { operation: PressedOperation::Animation(sent) } => Some(sent),
                _ => None,
            })
            .collect();

        assert!(
            matches!(sides.as_slice(), [AnimationEditorCommand::SelectSideKeys { before: false, extend }] if *extend == held.shift),
            "nla.select_leftright's CHECK row for {held:?}: {commands:?}"
        );
    }

    Ok(())
}

#[test]
fn a_shift_right_press_in_the_graph_editor_sets_the_cursor_frame_and_value_as_one_graph_cursor_set() -> TestOutcome {
    let (mut region, mut atlas) = empty_region(AnimationEditorKind::Graph)?;
    let commands = gesture_commands(
        &mut region,
        &mut atlas,
        LogicalPointerButton::Secondary,
        modifiers(true, false, false, false),
        false,
    );
    let cursor_sets: Vec<(f32, f32)> = commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator {
                operation: PressedOperation::Animation(AnimationEditorCommand::SetGraphCursor { frame, cursor_value }),
            } => Some((*frame, *cursor_value)),
            _ => None,
        })
        .collect();

    assert_eq!(cursor_sets.len(), 1, "graph.cursor_set once: {commands:?}");
    assert!(frames_set(&commands).is_empty(), "the frame is the operation's, never a property set: {commands:?}");
    assert!(cursor_sets[0].0.fract() == 0.0, "the frame is rounded as graphview_cursor_apply rounds it");

    Ok(())
}
