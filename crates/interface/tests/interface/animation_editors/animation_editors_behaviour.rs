use melyth_action_values::operator_connection::OperatorId;
use std::time::{Duration, Instant};

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::animation_editors::animation_command::{
    AnimationEditorCommand, ChannelToggle, DragTarget, StripPick,
};
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editor_paths::{
    AREA_ONLY_SELECTED, FRAME_CURRENT_PATH, KEY_FRAME, KEY_INTERPOLATION, SNAP_KEYS,
};
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::animation_snapshot::HeaderFacts;
use melyth_interface::animation_editors::animation_snapshot::{
    AnimationEditorsSnapshot, ChannelLine, ChannelLineKind, CurveKeyPoint, CurveLine, CurvePart, DiamondKey,
    FrameRange, KeySliderFacts, StripBox,
};
use melyth_interface::animation_editors::editor_geometry::key_icon_side_points;
use melyth_interface::animation_editors::sidebar_facts::{ActiveCurveFacts, ActiveKeyFacts};
use melyth_interface::animation_editors::sidebar_tables::VIEW_PANEL;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::header_menu::HeaderMenu;
use melyth_interface::panels::recorded_tables::recorded_panels_of_tab;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 400.0, scroll_y_points: 0.0 };
const ROWS_TOP: f32 = 51.0;
const ROW_HEIGHT: f32 = 16.0;
const ROW_STEP: f32 = 18.0;
const CANVAS_X: f32 = 200.0;
const POINTS_PER_FRAME: f32 = 10.0;
const RULER_Y: f32 = 37.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn point(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn x_of(frame: f32) -> f32 {
    CANVAS_X + frame * POINTS_PER_FRAME
}

fn row_y(index: usize) -> f32 {
    ROWS_TOP + index as f32 * ROW_STEP + 0.5 * ROW_HEIGHT
}

fn key(frame: f32, selected: bool) -> DiamondKey {
    DiamondKey { frame, selected, ..DiamondKey::default() }
}

fn line(key_text: &str, name: &str, kind: ChannelLineKind, depth: u32, keys: Vec<DiamondKey>) -> ChannelLine {
    ChannelLine { depth, keys, ..ChannelLine::new(key_text, name, kind) }
}

fn dope_sheet_snapshot() -> AnimationEditorsSnapshot {
    AnimationEditorsSnapshot {
        channels: vec![
            line(
                "summary",
                "Summary",
                ChannelLineKind::Summary,
                0,
                vec![key(10.0, false), key(20.0, true), key(40.0, false)],
            ),
            line("owner", "Cube", ChannelLineKind::Owner, 1, vec![key(10.0, false), key(20.0, true)]),
            line("curve.x", "X Location", ChannelLineKind::Curve, 2, vec![key(10.0, false), key(20.0, true)]),
            line("curve.y", "Y Location", ChannelLineKind::Curve, 2, vec![key(40.0, false)]),
        ],
        header: HeaderFacts {
            menus: vec![
                HeaderMenu { title: "View".to_owned(), menu_id: "DOPESHEET_MT_view".to_owned() },
                HeaderMenu { title: "Select".to_owned(), menu_id: "DOPESHEET_MT_select".to_owned() },
            ],
            ..Default::default()
        },
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..AnimationEditorsSnapshot::default()
    }
}

fn graph_snapshot() -> AnimationEditorsSnapshot {
    let points = vec![
        CurveKeyPoint { frame: 10.0, key_value: 0.0, left: [5.0, 0.0], right: [15.0, 0.0], ..Default::default() },
        CurveKeyPoint { frame: 50.0, key_value: 1.0, left: [45.0, 1.0], right: [55.0, 1.0], ..Default::default() },
    ];
    let samples = (0..=1000).map(|sample| sample as f32 / 1000.0).collect();

    AnimationEditorsSnapshot {
        channels: vec![line("curve.x", "X Location", ChannelLineKind::Curve, 0, Vec::new())],
        curves: vec![CurveLine {
            key: "curve.x".to_owned(),
            name: "X Location".to_owned(),
            reference: None,
            colour: None,
            selected: true,
            locked: false,
            muted: false,
            hidden: false,
            active: true,
            points,
            samples,
            sampled: FrameRange { first: -50.0, last: 150.0 },
            baked_ends: None,
        }],
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..AnimationEditorsSnapshot::default()
    }
}

fn nla_snapshot() -> AnimationEditorsSnapshot {
    let strips = vec![
        StripBox { name: "Walk".to_owned(), start: 10.0, end: 30.0, ..StripBox::default() },
        StripBox { name: "Run".to_owned(), start: 40.0, end: 60.0, selected: true, ..StripBox::default() },
    ];
    AnimationEditorsSnapshot {
        channels: vec![
            line("owner", "Cube", ChannelLineKind::Owner, 0, Vec::new()),
            ChannelLine { strips, depth: 1, ..ChannelLine::new("track.0", "NlaTrack", ChannelLineKind::NlaTrack) },
            ChannelLine {
                can_push_down: true,
                depth: 1,
                ..ChannelLine::new("nla_action", "Action", ChannelLineKind::NlaAction)
            },
        ],
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..AnimationEditorsSnapshot::default()
    }
}

fn region_with(
    editor: AnimationEditorKind,
    snapshot: AnimationEditorsSnapshot,
    atlas: &mut GlyphAtlas,
) -> AnimationEditorsRegion {
    let mut region = AnimationEditorsRegion::new(editor, "area.1");

    region.adopt(snapshot);
    region.respond(&RegionEvent::Resized { width_points: 1200.0, height_points: 400.0, pixels_per_point: 2.0 });
    region.laid_out(&REGION_VIEW, atlas);

    region
}

fn modifiers_with_shift() -> KeyModifiers {
    KeyModifiers { shift: true, ..KeyModifiers::default() }
}

fn press_with(at: RegionPoint, modifiers: KeyModifiers, clicks: u8) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button: LogicalPointerButton::Primary, modifiers, clicks }
}

fn press(at: RegionPoint) -> RegionEvent {
    press_with(at, KeyModifiers::default(), 1)
}

fn release(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    }
}

fn moved(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point: at, modifiers: KeyModifiers::default() }
}

fn editor_commands(commands: &[RegionCommand]) -> Vec<AnimationEditorCommand> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation: PressedOperation::Animation(command) } => Some(command.clone()),
            _ => None,
        })
        .collect()
}

fn send_events(
    region: &mut AnimationEditorsRegion,
    atlas: &mut GlyphAtlas,
    events: &[RegionEvent],
) -> Vec<RegionCommand> {
    let mut commands = Vec::new();

    for event in events {
        commands.extend(region.respond(event).commands);
        region.laid_out(&REGION_VIEW, atlas);
    }

    commands
}

fn centre_of(region: &mut AnimationEditorsRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<RegionPoint> {
    let laid = region.laid_out(&REGION_VIEW, atlas);
    let target = laid.hits.targets.iter().find(|target| target.control_id == control_id)?;

    Some(point(target.rect.x + 0.5 * target.rect.width, target.rect.y + 0.5 * target.rect.height))
}

#[test]
fn every_command_survives_its_operator_id() -> TestOutcome {
    let commands = vec![
        AnimationEditorCommand::ClickChannel {
            channel: "{\"kind\":\"summary\"}".to_owned(),
            extend: true,
            extend_range: false,
            children_only: false,
        },
        AnimationEditorCommand::SelectChannelKeys { channel: "a|b".to_owned(), extend: false },
        AnimationEditorCommand::FlipChannelSetting { channel: "c".to_owned(), setting: ChannelToggle::Protect },
        AnimationEditorCommand::PushDown { channel: "d".to_owned() },
        AnimationEditorCommand::ClickKeys {
            channel: "e".to_owned(),
            frame: 12.5,
            threshold_frames: 0.6,
            extend: false,
            column: true,
        },
        AnimationEditorCommand::ClickCurvePoint {
            curve: "f".to_owned(),
            frame: 3.0,
            part: CurvePart::RightHandle,
            extend: true,
            column: false,
        },
        AnimationEditorCommand::DeselectAllKeys,
        AnimationEditorCommand::BoxSelectKeys {
            first_channel: "g".to_owned(),
            last_channel: "h".to_owned(),
            frames: [1.0, 9.0],
            extend: false,
            deselect: true,
        },
        AnimationEditorCommand::BoxSelectCurvePoints {
            frames: [1.0, 2.0],
            values: [-0.5, 0.25],
            extend: true,
            deselect: false,
        },
        AnimationEditorCommand::ClickStrip { strip: None, extend: false },
        AnimationEditorCommand::ClickStrip {
            strip: Some(StripPick { channel: "i".to_owned(), strip: 3 }),
            extend: true,
        },
        AnimationEditorCommand::BoxSelectStrips {
            strips: vec![
                StripPick { channel: "j".to_owned(), strip: 0 },
                StripPick { channel: "k".to_owned(), strip: 2 },
            ],
            extend: false,
            deselect: false,
        },
        AnimationEditorCommand::BoxSelectStrips { strips: Vec::new(), extend: true, deselect: true },
        AnimationEditorCommand::StartDrag { target: DragTarget::Strips },
        AnimationEditorCommand::UpdateDrag { frames: 4.0, values: -1.5, precise: true },
        AnimationEditorCommand::FinishDrag { cancelled: true },
        AnimationEditorCommand::ApplyKeySlider,
        AnimationEditorCommand::CancelKeySlider,
    ];

    for command in commands {
        let id = command.operator_id();

        assert!(AnimationEditorCommand::is_command_id(&id));
        assert_eq!(AnimationEditorCommand::from_operator_id(&id)?, command);
    }

    assert!(AnimationEditorCommand::from_operator_id(OperatorId::SCREEN_ANIMATION_PLAY.idname()).is_err());
    assert!(AnimationEditorCommand::from_operator_id("animation_editors.nothing").is_err());

    Ok(())
}

#[test]
fn dope_sheet_lays_out_header_rows_toggles_and_diamonds() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let control_ids: Vec<&str> = laid.hits.targets.iter().map(|target| target.control_id.as_str()).collect();

    for expected in [
        "menu.DOPESHEET_MT_view",
        "menu.DOPESHEET_MT_select",
        AREA_ONLY_SELECTED,
        SNAP_KEYS,
        "menu.DOPESHEET_PT_filters",
    ] {
        assert!(control_ids.contains(&expected), "missing {expected} in {control_ids:?}");
    }

    let header_targets = laid.hits.targets.iter().filter(|target| target.rect.y < 26.0);

    assert!(header_targets.clone().all(|target| target.rect.max_y() <= 26.0));

    let mute_of = |key_text: &str| {
        AnimationEditorCommand::FlipChannelSetting { channel: key_text.to_owned(), setting: ChannelToggle::Mute }
            .operator_id()
    };

    assert!(!control_ids.contains(&mute_of("summary").as_str()), "the summary has no mute toggle");
    assert!(
        !control_ids.contains(&mute_of("owner").as_str()),
        "a data-block row mutes only in the Nonlinear Animation editor"
    );
    for (index, key_text) in [(2, "curve.x"), (3, "curve.y")] {
        let mute =
            laid.hits.targets.iter().find(|target| target.control_id == mute_of(key_text)).ok_or("mute missing")?;
        let row_top = ROWS_TOP + index as f32 * ROW_STEP;

        assert_eq!(mute.rect.y, row_top);
        assert!(mute.rect.max_x() <= CANVAS_X);
    }

    let diamond_centres: Vec<(f32, f32)> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(box_drawn)
                if (box_drawn.rect.width - box_drawn.rect.height).abs() < 0.01
                    && box_drawn.radius_points >= 0.5 * box_drawn.rect.width - 0.01
                    && box_drawn.rect.width <= key_icon_side_points() =>
            {
                Some((box_drawn.rect.x + 0.5 * box_drawn.rect.width, box_drawn.rect.y + 0.5 * box_drawn.rect.height))
            }
            _ => None,
        })
        .collect();

    for (frame, row) in [(10.0, 0), (20.0, 0), (40.0, 0), (10.0, 2), (40.0, 3)] {
        let expected = (x_of(frame).round(), row_y(row).round());
        assert!(
            diamond_centres
                .iter()
                .any(|centre| (centre.0 - expected.0).abs() < 0.01 && (centre.1 - expected.1).abs() < 0.01),
            "no diamond at frame {frame} row {row}"
        );
    }

    Ok(())
}

#[test]
fn channel_rows_click_double_click_and_toggle() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);
    let at = point(60.0, row_y(2));

    let clicked = send_events(&mut region, &mut atlas, &[press(at), release(at)]);

    assert_eq!(
        editor_commands(&clicked),
        vec![AnimationEditorCommand::ClickChannel {
            channel: "curve.x".to_owned(),
            extend: false,
            extend_range: false,
            children_only: false
        }]
    );

    let extended = send_events(&mut region, &mut atlas, &[press_with(at, modifiers_with_shift(), 1), release(at)]);

    assert_eq!(
        editor_commands(&extended),
        vec![AnimationEditorCommand::ClickChannel {
            channel: "curve.x".to_owned(),
            extend: false,
            extend_range: true,
            children_only: false
        }]
    );

    let doubled = send_events(&mut region, &mut atlas, &[press_with(at, KeyModifiers::default(), 2), release(at)]);

    assert_eq!(
        editor_commands(&doubled),
        vec![AnimationEditorCommand::SelectChannelKeys { channel: "curve.x".to_owned(), extend: false }]
    );

    let lock_command =
        AnimationEditorCommand::FlipChannelSetting { channel: "curve.y".to_owned(), setting: ChannelToggle::Protect };
    let lock = centre_of(&mut region, &mut atlas, &lock_command.operator_id()).ok_or("lock toggle missing")?;
    let flipped = send_events(&mut region, &mut atlas, &[press(lock), release(lock)]);

    assert_eq!(flipped, vec![RegionCommand::RunOperator { operation: PressedOperation::Animation(lock_command) }]);

    let expand_id =
        AnimationEditorCommand::FlipChannelSetting { channel: "owner".to_owned(), setting: ChannelToggle::Expand }
            .operator_id();

    assert!(centre_of(&mut region, &mut atlas, &expand_id).is_some(), "owner rows expand");

    Ok(())
}

#[test]
fn pressing_a_key_selects_it_and_dragging_moves_whole_frames() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);
    let at = point(x_of(10.0), row_y(2));

    let pressed = send_events(&mut region, &mut atlas, &[press(at)]);
    let threshold = 0.5 * key_icon_side_points() / POINTS_PER_FRAME;

    assert_eq!(
        editor_commands(&pressed),
        vec![AnimationEditorCommand::ClickKeys {
            channel: "curve.x".to_owned(),
            frame: 10.0,
            threshold_frames: threshold,
            extend: false,
            column: false
        }]
    );

    let dragged =
        send_events(&mut region, &mut atlas, &[moved(point(at.x + 32.0, at.y + 5.0)), moved(point(at.x + 34.0, at.y))]);

    assert_eq!(
        editor_commands(&dragged),
        vec![
            AnimationEditorCommand::StartDrag { target: DragTarget::Keys },
            AnimationEditorCommand::UpdateDrag { frames: 3.0, values: 0.0, precise: false },
        ]
    );

    let released = send_events(&mut region, &mut atlas, &[release(point(at.x + 34.0, at.y))]);

    assert_eq!(editor_commands(&released), vec![AnimationEditorCommand::FinishDrag { cancelled: false }]);

    Ok(())
}

#[test]
fn escape_cancels_a_key_drag_and_a_still_click_on_a_selected_key_selects_only_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);
    let at = point(x_of(20.0), row_y(2));

    let pressed = send_events(&mut region, &mut atlas, &[press(at)]);

    assert!(editor_commands(&pressed).is_empty(), "a selected key waits for release or a drag");

    let still = send_events(&mut region, &mut atlas, &[release(at)]);

    assert!(
        matches!(editor_commands(&still).as_slice(), [AnimationEditorCommand::ClickKeys { frame, extend: false, .. }] if *frame == 20.0)
    );

    let dragged = send_events(&mut region, &mut atlas, &[press(at), moved(point(at.x + 20.0, at.y))]);

    assert_eq!(editor_commands(&dragged)[0], AnimationEditorCommand::StartDrag { target: DragTarget::Keys });

    let cancelled = send_events(
        &mut region,
        &mut atlas,
        &[RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: KeyModifiers::default() }],
    );

    assert_eq!(editor_commands(&cancelled), vec![AnimationEditorCommand::FinishDrag { cancelled: true }]);

    Ok(())
}

#[test]
fn box_select_in_the_dope_sheet_names_its_rows_and_frames() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);
    let start = point(x_of(5.0), row_y(1));
    let end = point(x_of(25.0), row_y(3));

    let commands = send_events(
        &mut region,
        &mut atlas,
        &[press(start), moved(point(x_of(15.0), row_y(2))), moved(end), release(end)],
    );
    let decoded = editor_commands(&commands);
    let [
        AnimationEditorCommand::ClickKeys { channel, .. },
        AnimationEditorCommand::BoxSelectKeys { first_channel, last_channel, frames, extend, deselect },
    ] = decoded.as_slice()
    else {
        return Err(format!("unexpected {commands:?}").into());
    };

    assert_eq!(channel, "owner", "action.clickselect runs on the press, before the drag's box (keymap case 404)");
    assert_eq!((first_channel.as_str(), last_channel.as_str()), ("owner", "curve.y"));
    assert!((frames[0] - 5.0).abs() < 1e-4 && (frames[1] - 25.0).abs() < 1e-4, "{frames:?}");
    assert!(!extend && !deselect);

    Ok(())
}

#[test]
fn scrubbing_the_ruler_sets_the_frame_as_one_gesture() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);

    let commands = send_events(
        &mut region,
        &mut atlas,
        &[press(point(x_of(30.0), RULER_Y)), moved(point(x_of(35.2), RULER_Y)), release(point(x_of(35.2), RULER_Y))],
    );
    let frames: Vec<(i64, Option<u64>)> = commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::SetProperty { field: path, value: ShownValue::Whole(frame), gesture }
                if path == FRAME_CURRENT_PATH =>
            {
                Some((*frame, *gesture))
            }
            _ => None,
        })
        .collect();

    assert_eq!(frames.iter().map(|(frame, _)| *frame).collect::<Vec<_>>(), vec![30, 35]);
    assert!(frames[0].1.is_some() && frames[0].1 == frames[1].1);

    let mut drivers = region_with(AnimationEditorKind::Drivers, graph_snapshot(), &mut atlas);
    let ignored = send_events(
        &mut drivers,
        &mut atlas,
        &[press(point(x_of(30.0), RULER_Y)), release(point(x_of(30.0), RULER_Y))],
    );

    assert!(
        ignored.iter().all(|command| !matches!(command, RegionCommand::SetProperty { .. })),
        "drivers do not scrub"
    );

    Ok(())
}

#[test]
fn graph_picks_points_and_handles_and_drags_values() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::Graph, graph_snapshot(), &mut atlas);
    let range = region.value_range();
    let plot_bottom = 400.0;
    let plot_height = plot_bottom - ROWS_TOP;
    let y_of = |shown_value: f32| plot_bottom - (shown_value - range.bottom) / (range.top - range.bottom) * plot_height;

    let key_at = point(x_of(50.0), y_of(1.0));
    let pressed = send_events(&mut region, &mut atlas, &[press(key_at)]);

    assert_eq!(
        editor_commands(&pressed),
        vec![AnimationEditorCommand::ClickCurvePoint {
            curve: "curve.x".to_owned(),
            frame: 50.0,
            part: CurvePart::Key,
            extend: false,
            column: false
        }]
    );

    let dragged = send_events(
        &mut region,
        &mut atlas,
        &[moved(point(key_at.x + 20.0, key_at.y - 40.0)), release(point(key_at.x + 20.0, key_at.y - 40.0))],
    );
    let update = editor_commands(&dragged).into_iter().find_map(|command| match command {
        AnimationEditorCommand::UpdateDrag { frames, values, .. } => Some((frames, values)),
        _ => None,
    });
    let (frames, values) = update.ok_or("no drag update")?;

    assert_eq!(frames, 2.0);
    assert!((values - 40.0 * (range.top - range.bottom) / plot_height).abs() < 1e-3, "values {values}");

    let handle_at = point(x_of(55.0), y_of(1.0));
    let handle = send_events(&mut region, &mut atlas, &[press(handle_at), release(handle_at)]);

    assert!(matches!(
        editor_commands(&handle).first(),
        Some(AnimationEditorCommand::ClickCurvePoint { part: CurvePart::RightHandle, .. })
    ));

    let empty = point(x_of(80.0), y_of(0.05));
    let cleared = send_events(&mut region, &mut atlas, &[press(empty), release(empty)]);

    assert_eq!(editor_commands(&cleared), vec![AnimationEditorCommand::DeselectAllKeys]);

    let boxed = send_events(
        &mut region,
        &mut atlas,
        &[
            press(point(x_of(5.0), y_of(0.5))),
            moved(point(x_of(60.0), y_of(1.1))),
            release(point(x_of(60.0), y_of(1.1))),
        ],
    );

    assert!(matches!(
        editor_commands(&boxed).as_slice(),
        [AnimationEditorCommand::DeselectAllKeys, AnimationEditorCommand::BoxSelectCurvePoints { .. }]
    ));

    Ok(())
}

#[test]
fn nla_clicks_and_drags_strips_and_pushes_down_actions() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::NonlinearAnimation, nla_snapshot(), &mut atlas);
    let on_walk = point(x_of(20.0), row_y(1));

    let pressed = send_events(&mut region, &mut atlas, &[press(on_walk)]);

    assert_eq!(
        editor_commands(&pressed),
        vec![AnimationEditorCommand::ClickStrip {
            strip: Some(StripPick { channel: "track.0".to_owned(), strip: 0 }),
            extend: false
        }]
    );

    let dragged = send_events(
        &mut region,
        &mut atlas,
        &[moved(point(on_walk.x + 50.0, on_walk.y)), release(point(on_walk.x + 50.0, on_walk.y))],
    );

    assert_eq!(
        editor_commands(&dragged),
        vec![
            AnimationEditorCommand::StartDrag { target: DragTarget::Strips },
            AnimationEditorCommand::UpdateDrag { frames: 5.0, values: 0.0, precise: false },
            AnimationEditorCommand::FinishDrag { cancelled: false },
        ]
    );

    let empty = point(x_of(80.0), row_y(1));
    let cleared = send_events(&mut region, &mut atlas, &[press(empty), release(empty)]);

    assert_eq!(editor_commands(&cleared), vec![AnimationEditorCommand::ClickStrip { strip: None, extend: false }]);

    let boxed = send_events(
        &mut region,
        &mut atlas,
        &[press(point(x_of(5.0), row_y(0))), moved(point(x_of(45.0), row_y(2))), release(point(x_of(45.0), row_y(2)))],
    );
    let decoded = editor_commands(&boxed);
    let [
        AnimationEditorCommand::ClickStrip { strip: None, extend: false },
        AnimationEditorCommand::BoxSelectStrips { strips, .. },
    ] = decoded.as_slice()
    else {
        return Err("no strip box".into());
    };

    assert_eq!(strips.len(), 2);

    let push_down_command = AnimationEditorCommand::PushDown { channel: "nla_action".to_owned() };
    let push_down = centre_of(&mut region, &mut atlas, &push_down_command.operator_id()).ok_or("push down missing")?;
    let pushed = send_events(&mut region, &mut atlas, &[press(push_down), release(push_down)]);

    assert_eq!(pushed, vec![RegionCommand::RunOperator { operation: PressedOperation::Animation(push_down_command) }]);

    Ok(())
}

#[test]
fn scrolling_pans_and_zooming_narrows_the_view() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);
    let in_canvas = point(x_of(50.0), row_y(1));

    region.respond(&RegionEvent::Scrolled { point: in_canvas, delta_x_points: 100.0, delta_y_points: 0.0 });

    let panned = region.view_range();

    assert!((panned.first + 10.0).abs() < 1e-3 && (panned.last - 90.0).abs() < 1e-3, "{panned:?}");

    region.respond(&RegionEvent::ModifiedScroll {
        point: in_canvas,
        delta_x_points: 0.0,
        delta_y_points: 50.0,
        modifiers: KeyModifiers { command: true, ..KeyModifiers::default() },
    });

    let zoomed = region.view_range();

    assert!(zoomed.span() < panned.span());

    let anchor = zoomed.first + (in_canvas.x - CANVAS_X) / 1000.0 * zoomed.span();

    assert!((anchor - 40.0).abs() < 1e-3, "zoom keeps the frame under the pointer: {anchor}");

    region.respond(&RegionEvent::KeyPressed { key: "home".to_owned(), modifiers: KeyModifiers::default() });

    while region.advance_time(0.02) {}

    assert_eq!(region.view_range(), FrameRange { first: -9.0, last: 260.0 });

    Ok(())
}

#[test]
fn header_toggles_and_menus_answer_as_properties_and_menus() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);

    let toggle = centre_of(&mut region, &mut atlas, AREA_ONLY_SELECTED).ok_or("toggle missing")?;
    let flipped = send_events(&mut region, &mut atlas, &[press(toggle), release(toggle)]);

    assert_eq!(
        flipped,
        vec![RegionCommand::SetProperty {
            field: AREA_ONLY_SELECTED.to_owned().into(),
            value: ShownValue::Flag(false),
            gesture: None
        }]
    );

    let menu = centre_of(&mut region, &mut atlas, "menu.DOPESHEET_MT_select").ok_or("menu missing")?;
    let opened = send_events(&mut region, &mut atlas, &[press(menu)]);

    assert!(
        matches!(opened.as_slice(), [RegionCommand::OpenRecordedMenu { menu, .. }] if menu == "DOPESHEET_MT_select")
    );

    let context = send_events(
        &mut region,
        &mut atlas,
        &[RegionEvent::PointerPressed {
            point: point(x_of(50.0), row_y(1)),
            button: LogicalPointerButton::Secondary,
            modifiers: KeyModifiers::default(),
            clicks: 1,
        }],
    );

    assert!(
        matches!(context.as_slice(), [RegionCommand::OpenMenu { control_id, .. }] if control_id == "menu.DOPESHEET_MT_context_menu")
    );

    Ok(())
}

#[test]
fn graph_sidebar_edits_the_active_keyframe() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = graph_snapshot();

    snapshot.sidebar.active_curve = Some(ActiveCurveFacts {
        name: "X Location".to_owned(),
        path: "location".to_owned(),
        ..ActiveCurveFacts::default()
    });
    snapshot.sidebar.active_key =
        Some(ActiveKeyFacts { interpolation: "bezier".to_owned(), frame: 10.0, ..ActiveKeyFacts::default() });

    let mut region = region_with(AnimationEditorKind::Graph, snapshot, &mut atlas);

    region.set_sidebar_shown(true);

    let field = centre_of(&mut region, &mut atlas, KEY_FRAME).ok_or("key frame field missing")?;

    assert!(field.x > 1200.0 - 220.0, "the field sits in the sidebar at {field:?}");
    assert!(centre_of(&mut region, &mut atlas, KEY_INTERPOLATION).is_some());

    let dragged = send_events(
        &mut region,
        &mut atlas,
        &[
            press(field),
            moved(point(field.x + 10.0, field.y)),
            moved(point(field.x + 30.0, field.y)),
            release(point(field.x + 30.0, field.y)),
        ],
    );

    assert!(
        dragged
            .iter()
            .any(|command| matches!(command, RegionCommand::SetProperty { field: path, .. } if path == KEY_FRAME))
    );

    Ok(())
}

#[test]
fn key_slider_overlay_applies_and_cancels() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = dope_sheet_snapshot();

    snapshot.key_slider =
        Some(KeySliderFacts { title: "Breakdown".to_owned(), factor: 0.5, minimum: 0.0, maximum: 1.0 });

    let mut region = region_with(AnimationEditorKind::DopeSheet, snapshot, &mut atlas);

    for command in [AnimationEditorCommand::ApplyKeySlider, AnimationEditorCommand::CancelKeySlider] {
        let id = command.operator_id();
        let button = centre_of(&mut region, &mut atlas, &id).ok_or("slider button missing")?;
        let clicked = send_events(&mut region, &mut atlas, &[press(button), release(button)]);

        let ran: Vec<String> =
            clicked.iter().filter_map(RegionCommand::run_operation).map(PressedOperation::control_id).collect();

        assert_eq!(ran, vec![id]);
    }

    Ok(())
}

#[test]
fn panning_the_graph_past_its_samples_asks_for_a_new_snapshot() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::Graph, graph_snapshot(), &mut atlas);

    assert!(!region.wants_snapshot());

    region.respond(&RegionEvent::Scrolled {
        point: point(x_of(50.0), 200.0),
        delta_x_points: -800.0,
        delta_y_points: 0.0,
    });
    assert!(region.wants_snapshot());

    let request = region.snapshot_request();

    assert!(request.frames.contains_range(region.view_range()));
    assert!(request.samples >= 2);

    Ok(())
}

fn median_of(mut samples: Vec<Duration>) -> Duration {
    samples.sort();

    samples[samples.len() / 2]
}

#[test]
fn fifty_channels_of_twenty_keys_lay_out_within_a_millisecond() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let channels: Vec<ChannelLine> = (0..50)
        .map(|index| {
            let keys = (0..20).map(|number| key(number as f32 * 5.0, number % 3 == 0)).collect();
            line(&format!("curve.{index}"), &format!("Channel {index}"), ChannelLineKind::Curve, 1, keys)
        })
        .collect();
    let snapshot = AnimationEditorsSnapshot {
        channels,
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..dope_sheet_snapshot()
    };
    let tall_view = RegionView { width_points: 1200.0, height_points: 900.0, scroll_y_points: 0.0 };
    let mut region = AnimationEditorsRegion::new(AnimationEditorKind::DopeSheet, "area.timing");

    region.adopt(snapshot);
    region.respond(&RegionEvent::Resized { width_points: 1200.0, height_points: 900.0, pixels_per_point: 2.0 });
    region.laid_out(&tall_view, &mut atlas);

    let mut layouts = Vec::new();

    for step in 0..40 {
        let delta = if step % 2 == 0 { 3.0 } else { -3.0 };

        region.respond(&RegionEvent::Scrolled {
            point: point(600.0, 300.0),
            delta_x_points: delta,
            delta_y_points: 0.0,
        });

        let started = Instant::now();

        region.laid_out(&tall_view, &mut atlas);
        layouts.push(started.elapsed());
    }

    let layout = median_of(layouts);

    println!("laid_out of 50 channels x 20 keys: median {layout:?}");
    assert!(layout < Duration::from_millis(1), "layout took {layout:?}");

    Ok(())
}

#[test]
fn every_editor_property_path_names_one_property() {
    use melyth_interface::animation_editors::editor_property::EditorProperty;

    for path in [AREA_ONLY_SELECTED, SNAP_KEYS, KEY_FRAME, KEY_INTERPOLATION] {
        let property = EditorProperty::of_path(path);

        assert!(property.is_some(), "{path} is not a property");
        assert_eq!(property.map(EditorProperty::path), Some(path));
        assert!(EditorProperty::is_editor_path(path));
    }

    assert_eq!(EditorProperty::of_path("scene.frame_current"), None);
}

#[test]
fn every_animation_editor_draws_the_one_playhead_s_reference_measures() -> TestOutcome {
    let mut atlas = load_system_atlas()?;

    for editor in [AnimationEditorKind::DopeSheet, AnimationEditorKind::Graph] {
        let snapshot = match editor {
            AnimationEditorKind::Graph => graph_snapshot(),
            _ => dope_sheet_snapshot(),
        };
        let mut region = region_with(editor, snapshot, &mut atlas);
        let laid = region.laid_out(&REGION_VIEW, &mut atlas);
        let box_heights: Vec<f32> = laid
            .draw
            .items
            .iter()
            .filter_map(|drawn| match drawn {
                DrawItem::RoundBox(round) if round.radius_points == 4.0 => Some(round.rect.height),
                _ => None,
            })
            .collect();
        let stalk_widths: Vec<f32> = laid
            .draw
            .items
            .iter()
            .filter_map(|drawn| match drawn {
                DrawItem::Line(line) if line.from.x == line.to.x && line.width_points > 1.0 => Some(line.width_points),
                _ => None,
            })
            .collect();

        assert!(
            box_heights.contains(&19.0),
            "{editor:?} leaves the reference's two-point box margin in the 23-point scrub strip \
             (box_margin = 2.0f * UI_SCALE_FAC, melyth/source/melyth/editors/animation/time_scrub_ui.cc:113): \
             {box_heights:?}"
        );
        assert!(
            stalk_widths.contains(&3.0),
            "{editor:?} fills the stalk with the reference's 2 * U.pixelsize + 1 points \
             (melyth/source/melyth/editors/animation/time_scrub_ui.cc:152-160): {stalk_widths:?}"
        );
        assert!(
            stalk_widths.contains(&5.0),
            "{editor:?} adds the reference's one-point shadow each side of the stalk \
             (melyth/source/melyth/editors/animation/time_scrub_ui.cc:152-165): {stalk_widths:?}"
        );
    }

    Ok(())
}

#[test]
fn nla_duplicate_and_preview_range_keys_pass_through_to_the_keymap() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::NonlinearAnimation, nla_snapshot(), &mut atlas);

    let cases = [
        ("d", KeyModifiers { shift: true, ..KeyModifiers::default() }),
        ("d", KeyModifiers { option: true, ..KeyModifiers::default() }),
        ("p", KeyModifiers { option: true, command: true, ..KeyModifiers::default() }),
    ];

    for (key, modifiers) in cases {
        let reply = region.respond(&RegionEvent::KeyPressed { key: key.to_owned(), modifiers });

        assert!(
            reply.commands.is_empty(),
            "NLA region must leave {key} ({modifiers:?}) to the NLA Editor keymap so it runs once: {:?}",
            reply.commands
        );
    }

    Ok(())
}

#[test]
fn graph_view_panel_is_recorded_and_matches_the_sidebar_panel_id() -> TestOutcome {
    let panels = recorded_panels_of_tab("sidebar.graph.view");
    let view_panel = panels
        .iter()
        .find(|panel| panel.id == VIEW_PANEL)
        .ok_or("GRAPH_PT_view missing from recorded_panels_editors.tsv")?;

    assert_eq!(view_panel.title, "Show Cursor");
    assert_eq!(
        view_panel.body.iter().map(|row| row.title.as_str()).collect::<Vec<&str>>(),
        vec!["Show Cursor", "Cursor X", "Y", "Cursor to Selection", "Cursor Value to Selection"],
        "graph_buttons.cc:120-164 draws the cursor toggle, both positions and the two snapping operators"
    );

    Ok(())
}
