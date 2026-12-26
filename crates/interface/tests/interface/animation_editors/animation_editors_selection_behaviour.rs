use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::animation_editors::animation_command::{AnimationEditorCommand, DragTarget, KeyPick};
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editor_paths::{
    ADD_CURVE_MODIFIER, ANIM_DATA_INFLUENCE, DRIVER_EXPRESSION, FRAME_CURRENT_PATH, SLOT_NAME,
};
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::animation_sidebar_tab::AnimationSidebarTab;
use melyth_interface::animation_editors::animation_snapshot::{
    AnimationEditorsSnapshot, ChannelLine, ChannelLineKind, DiamondKey, FrameRange, MarkerFlag,
};
use melyth_interface::animation_editors::editor_field_path::{FieldPath, ModifierOwner, ModifierSetting};
use melyth_interface::animation_editors::sidebar_facts::{
    ActiveCurveFacts, AnimDataFacts, DriverFacts, DriverTargetFacts, DriverVariableFacts, FieldRow, FieldShown,
    ModifierCard, SlotFacts,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 400.0, scroll_y_points: 0.0 };
const ROWS_TOP: f32 = 49.0;
const ROW_HEIGHT: f32 = 16.0;
const ROW_STEP: f32 = 18.0;
const CANVAS_X: f32 = 200.0;
const POINTS_PER_FRAME: f32 = 10.0;
const MARKER_BAND_Y: f32 = 389.0;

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

fn marker(name: &str, frame: i32, selected: bool) -> MarkerFlag {
    MarkerFlag { name: name.to_owned(), frame, selected, camera: None }
}

fn dope_sheet_snapshot() -> AnimationEditorsSnapshot {
    AnimationEditorsSnapshot {
        channels: vec![
            ChannelLine {
                keys: vec![key(10.0, false), key(40.0, false)],
                ..ChannelLine::new("summary", "Summary", ChannelLineKind::Summary)
            },
            ChannelLine {
                depth: 1,
                keys: vec![key(10.0, false), key(20.0, false)],
                ..ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve)
            },
            ChannelLine {
                depth: 1,
                keys: vec![key(40.0, false)],
                ..ChannelLine::new("curve.y", "Y Location", ChannelLineKind::Curve)
            },
        ],
        markers: vec![marker("F_10", 10, false), marker("F_50", 50, true)],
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

fn press_button(at: RegionPoint, button: LogicalPointerButton, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button, modifiers, clicks: 1 }
}

fn press(at: RegionPoint) -> RegionEvent {
    press_button(at, LogicalPointerButton::Primary, KeyModifiers::default())
}

fn double_press(at: RegionPoint) -> RegionEvent {
    let modifiers = KeyModifiers::default();

    RegionEvent::PointerPressed { point: at, button: LogicalPointerButton::Primary, modifiers, clicks: 2 }
}

fn release_button(at: RegionPoint, button: LogicalPointerButton) -> RegionEvent {
    RegionEvent::PointerReleased { point: at, button, modifiers: KeyModifiers::default() }
}

fn release(at: RegionPoint) -> RegionEvent {
    release_button(at, LogicalPointerButton::Primary)
}

fn moved(at: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerMoved { point: at, modifiers }
}

fn key_press(key_name: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: key_name.to_owned(), modifiers: KeyModifiers::default() }
}

fn control() -> KeyModifiers {
    KeyModifiers { control: true, ..KeyModifiers::default() }
}

fn editor_commands(commands: &[RegionCommand]) -> Vec<AnimationEditorCommand> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => {
                AnimationEditorCommand::from_operator_id(&operation.control_id()).ok()
            }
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

fn picked_frames(commands: &[AnimationEditorCommand]) -> Vec<(String, f32)> {
    commands
        .iter()
        .flat_map(|command| match command {
            AnimationEditorCommand::PickKeys { keys, .. } => keys.clone(),
            _ => Vec::new(),
        })
        .map(|KeyPick { channel, frame }| (channel, frame))
        .collect()
}

#[test]
fn a_double_click_on_a_channel_renames_it_in_place() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = dope_sheet_snapshot();

    snapshot.channels[1].editable_name = Some("location".to_owned());

    let mut region = region_with(AnimationEditorKind::DopeSheet, snapshot, &mut atlas);
    let name_path = FieldPath::ChannelName { channel: "curve.x".to_owned() }.path();

    let started = send_events(&mut region, &mut atlas, &[double_press(point(60.0, row_y(1)))]);

    assert!(
        started.iter().any(
            |command| matches!(command, RegionCommand::StartTextEditing { control_id } if *control_id == name_path)
        ),
        "a double click starts editing the row's name: {started:?}"
    );
    assert!(editor_commands(&started).is_empty(), "renaming does not select the channel");

    let committed = send_events(
        &mut region,
        &mut atlas,
        &[RegionEvent::TextTyped { text: "Slide".to_owned() }, key_press("return")],
    );
    let renamed = committed.iter().find_map(|command| match command {
        RegionCommand::SetProperty { field: path, value: ShownValue::Text(text), .. } if path.path() == name_path => {
            Some(text.clone())
        }
        _ => None,
    });

    assert!(renamed.is_some_and(|text| text.ends_with("Slide")), "commit names the channel: {committed:?}");
    assert!(committed.iter().any(|command| matches!(command, RegionCommand::EndTextEditing)));

    let summary = send_events(&mut region, &mut atlas, &[double_press(point(60.0, row_y(0)))]);

    assert!(
        summary.iter().all(|command| !matches!(command, RegionCommand::StartTextEditing { .. })),
        "the summary row has no name to edit"
    );

    Ok(())
}

#[test]
fn circle_select_picks_keys_under_the_brush_and_ends_on_escape() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);
    let over = point(x_of(20.0), row_y(1));

    let commands = send_events(
        &mut region,
        &mut atlas,
        &[key_press("c"), moved(over, KeyModifiers::default()), press(over), release(over)],
    );
    let picked = picked_frames(&editor_commands(&commands));

    assert!(picked.contains(&("curve.x".to_owned(), 20.0)), "the brush picks the key under it: {picked:?}");
    assert!(!picked.iter().any(|(_, frame)| *frame == 40.0), "keys outside the brush stay: {picked:?}");

    send_events(&mut region, &mut atlas, &[key_press("escape")]);

    let after = send_events(&mut region, &mut atlas, &[press(over), release(over)]);

    assert!(picked_frames(&editor_commands(&after)).is_empty(), "escape leaves circle select");

    Ok(())
}

#[test]
fn control_secondary_drag_lassoes_keys() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);
    let corners = [
        point(x_of(5.0), row_y(1) - 6.0),
        point(x_of(25.0), row_y(1) - 6.0),
        point(x_of(25.0), row_y(1) + 6.0),
        point(x_of(5.0), row_y(1) + 6.0),
    ];

    let mut events = vec![press_button(corners[0], LogicalPointerButton::Secondary, control())];

    events.extend(corners[1..].iter().map(|corner| moved(*corner, control())));
    events.push(release_button(corners[3], LogicalPointerButton::Secondary));

    let commands = editor_commands(&send_events(&mut region, &mut atlas, &events));

    let mut picked = picked_frames(&commands);

    picked.sort_by(|first, second| first.1.total_cmp(&second.1));
    assert_eq!(picked, vec![("curve.x".to_owned(), 10.0), ("curve.x".to_owned(), 20.0)]);
    assert!(
        commands
            .iter()
            .any(|command| matches!(command, AnimationEditorCommand::PickKeys { extend: true, deselect: false, .. })),
        "a lasso adds to the selection"
    );

    Ok(())
}

#[test]
fn markers_select_on_click_and_drag_when_unlocked() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);

    let clicked = editor_commands(&send_events(
        &mut region,
        &mut atlas,
        &[press(point(x_of(10.0), MARKER_BAND_Y)), release(point(x_of(10.0), MARKER_BAND_Y))],
    ));

    assert_eq!(clicked, vec![AnimationEditorCommand::SelectMarker { frame: Some(10), extend: false, camera: false }]);

    let dragged = editor_commands(&send_events(
        &mut region,
        &mut atlas,
        &[
            press(point(x_of(50.0), MARKER_BAND_Y)),
            moved(point(x_of(53.0), MARKER_BAND_Y), KeyModifiers::default()),
            moved(point(x_of(56.0), MARKER_BAND_Y), KeyModifiers::default()),
            release(point(x_of(56.0), MARKER_BAND_Y)),
        ],
    ));

    assert!(dragged.contains(&AnimationEditorCommand::StartDrag { target: DragTarget::Markers }), "{dragged:?}");
    assert!(dragged.contains(&AnimationEditorCommand::FinishDrag { cancelled: false }));
    assert!(
        !dragged.iter().any(|command| matches!(command, AnimationEditorCommand::SelectMarker { .. })),
        "dragging an already selected marker keeps the selection"
    );

    let empty = editor_commands(&send_events(
        &mut region,
        &mut atlas,
        &[press(point(x_of(80.0), MARKER_BAND_Y)), release(point(x_of(80.0), MARKER_BAND_Y))],
    ));

    assert_eq!(empty, vec![AnimationEditorCommand::SelectMarker { frame: None, extend: false, camera: false }]);

    let mut locked_snapshot = dope_sheet_snapshot();

    locked_snapshot.markers_locked = true;

    let mut locked = region_with(AnimationEditorKind::DopeSheet, locked_snapshot, &mut atlas);
    let held = editor_commands(&send_events(
        &mut locked,
        &mut atlas,
        &[
            press(point(x_of(50.0), MARKER_BAND_Y)),
            moved(point(x_of(56.0), MARKER_BAND_Y), KeyModifiers::default()),
            moved(point(x_of(60.0), MARKER_BAND_Y), KeyModifiers::default()),
            release(point(x_of(60.0), MARKER_BAND_Y)),
        ],
    ));

    assert!(
        !held.iter().any(|command| matches!(command, AnimationEditorCommand::StartDrag { .. })),
        "locked markers stay"
    );

    Ok(())
}

#[test]
fn graph_sidebar_shows_modifier_cards_and_the_driver_panel() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = AnimationEditorsSnapshot {
        channels: vec![ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve)],
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..AnimationEditorsSnapshot::default()
    };

    snapshot.sidebar.active_curve =
        Some(ActiveCurveFacts { name: "X Location".to_owned(), ..ActiveCurveFacts::default() });
    snapshot.sidebar.driven_property = Some("X Location".to_owned());
    snapshot.sidebar.curve_modifiers = vec![ModifierCard {
        name: "Noise".to_owned(),
        muted: false,
        fields: vec![FieldRow {
            field: "strength".to_owned(),
            label: "Strength".to_owned(),
            element: None,
            shown: FieldShown::Number(1.0),
        }],
    }];
    snapshot.sidebar.driver = Some(DriverFacts {
        kind: "scripted".to_owned(),
        expression: "var * 2".to_owned(),
        use_self: false,
        issue: None,
        shown_number: None,
        variables: vec![DriverVariableFacts {
            name: "var".to_owned(),
            kind: "single_property".to_owned(),
            shown_number: None,
            targets: vec![DriverTargetFacts::default()],
        }],
    });

    let mut drivers = region_with(AnimationEditorKind::Drivers, snapshot.clone(), &mut atlas);

    drivers.set_sidebar_shown(true);

    assert_eq!(drivers.sidebar_tab(), Some(AnimationSidebarTab::Drivers), "the Drivers editor opens on Drivers");

    let variable = FieldPath::VariableName { index: 0 }.path();

    for control_id in [DRIVER_EXPRESSION, variable.as_str()] {
        let found = centre_of(&mut drivers, &mut atlas, control_id).ok_or(format!("{control_id} missing"))?;
        assert!(found.x > 1200.0 - 220.0, "{control_id} sits in the sidebar at {found:?}");
    }

    let mut region = region_with(AnimationEditorKind::Graph, snapshot, &mut atlas);

    region.set_sidebar_shown(true);
    region.set_sidebar_tab(AnimationSidebarTab::Modifiers);

    let muted = FieldPath::Modifier { owner: ModifierOwner::Curve, index: 0, setting: ModifierSetting::Muted }.path();
    let strength = FieldPath::Modifier {
        owner: ModifierOwner::Curve,
        index: 0,
        setting: ModifierSetting::Kind { field: "strength".to_owned(), element: None },
    }
    .path();
    let remove = AnimationEditorCommand::RemoveModifier { owner: ModifierOwner::Curve, index: 0 }.operator_id();

    for control_id in [ADD_CURVE_MODIFIER, muted.as_str(), strength.as_str(), remove.as_str()] {
        let found = centre_of(&mut region, &mut atlas, control_id).ok_or(format!("{control_id} missing"))?;
        assert!(found.x > 1200.0 - 220.0, "{control_id} sits in the sidebar at {found:?}");
    }

    let at = centre_of(&mut region, &mut atlas, &remove).ok_or("remove missing")?;
    let removed = editor_commands(&send_events(&mut region, &mut atlas, &[press(at), release(at)]));

    assert_eq!(removed, vec![AnimationEditorCommand::RemoveModifier { owner: ModifierOwner::Curve, index: 0 }]);

    Ok(())
}

#[test]
fn nla_and_dope_sheet_sidebars_show_animation_data_and_slot() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut nla = AnimationEditorsSnapshot {
        channels: vec![ChannelLine::new("owner", "Cube", ChannelLineKind::Owner)],
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..AnimationEditorsSnapshot::default()
    };

    nla.sidebar.has_active_object = true;
    nla.sidebar.anim_data =
        Some(AnimDataFacts { action: None, extend: "hold".to_owned(), blend: "replace".to_owned(), influence: 1.0 });

    let mut region = region_with(AnimationEditorKind::NonlinearAnimation, nla.clone(), &mut atlas);

    region.set_sidebar_shown(true);
    assert!(centre_of(&mut region, &mut atlas, ANIM_DATA_INFLUENCE).is_some(), "NLA shows Animation Data");

    let mut dope = nla;

    dope.sidebar.slot = Some(SlotFacts { name: "OBCube".to_owned(), id_type: "Object".to_owned() });

    let mut dope_region = region_with(AnimationEditorKind::DopeSheet, dope, &mut atlas);

    dope_region.set_sidebar_shown(true);
    assert!(centre_of(&mut dope_region, &mut atlas, SLOT_NAME).is_some(), "the dope sheet shows the slot name");

    Ok(())
}

#[test]
fn dopesheet_pointer_channel_click_and_column_click() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);
    let target = point(x_of(10.0), row_y(1));

    let option_cmd = KeyModifiers { option: true, command: true, ..KeyModifiers::default() };
    let option_ctrl = KeyModifiers { option: true, control: true, ..KeyModifiers::default() };
    let shift_option_cmd = KeyModifiers { shift: true, option: true, command: true, ..KeyModifiers::default() };
    let shift_option_ctrl = KeyModifiers { shift: true, option: true, control: true, ..KeyModifiers::default() };
    let option_only = KeyModifiers { option: true, ..KeyModifiers::default() };
    let shift_option = KeyModifiers { shift: true, option: true, ..KeyModifiers::default() };

    for (modifiers, extend) in
        [(option_cmd, false), (option_ctrl, false), (shift_option_cmd, true), (shift_option_ctrl, true)]
    {
        let commands = editor_commands(&send_events(
            &mut region,
            &mut atlas,
            &[press_button(target, LogicalPointerButton::Primary, modifiers), release(target)],
        ));
        assert_eq!(commands, vec![AnimationEditorCommand::SelectChannelKeys { channel: "curve.x".to_owned(), extend }]);
    }

    for (modifiers, extend) in [(option_only, false), (shift_option, true)] {
        let commands = editor_commands(&send_events(
            &mut region,
            &mut atlas,
            &[press_button(target, LogicalPointerButton::Primary, modifiers), release(target)],
        ));

        assert!(
            matches!(
                commands.as_slice(),
                [AnimationEditorCommand::ClickKeys { channel, column: true, extend: got_extend, .. }]
                    if channel == "curve.x" && *got_extend == extend
            ),
            "column click expected for {modifiers:?}, got {commands:?}"
        );
    }

    Ok(())
}

#[test]
fn dopesheet_pointer_select_leftright_and_box_sub() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = dope_sheet_snapshot();

    snapshot.current_frame = 25.0;

    let mut region = region_with(AnimationEditorKind::DopeSheet, snapshot, &mut atlas);
    let left_of_frame = point(x_of(15.0), row_y(1));
    let right_of_frame = point(x_of(40.0), row_y(2));

    let cmd = KeyModifiers { command: true, ..KeyModifiers::default() };
    let ctrl = KeyModifiers { control: true, ..KeyModifiers::default() };
    let shift_cmd = KeyModifiers { shift: true, command: true, ..KeyModifiers::default() };
    let shift_ctrl = KeyModifiers { shift: true, control: true, ..KeyModifiers::default() };

    for (at, modifiers, before, extend) in [
        (left_of_frame, cmd, true, false),
        (left_of_frame, ctrl, true, false),
        (right_of_frame, shift_cmd, false, true),
        (right_of_frame, shift_ctrl, false, true),
    ] {
        let commands = editor_commands(&send_events(
            &mut region,
            &mut atlas,
            &[press_button(at, LogicalPointerButton::Primary, modifiers), release(at)],
        ));
        assert_eq!(commands, vec![AnimationEditorCommand::SelectSideKeys { before, extend }]);
    }

    for modifiers in [cmd, ctrl] {
        let start = point(x_of(5.0), row_y(1));
        let end = point(x_of(25.0), row_y(2));
        let commands = editor_commands(&send_events(
            &mut region,
            &mut atlas,
            &[press_button(start, LogicalPointerButton::Primary, modifiers), moved(end, modifiers), release(end)],
        ));

        assert!(
            matches!(
                commands.as_slice(),
                [AnimationEditorCommand::BoxSelectKeys { extend: false, deselect: true, .. }]
            ),
            "box deselect expected for {modifiers:?}, got {commands:?}"
        );
    }

    Ok(())
}

#[test]
fn dopesheet_shift_secondary_press_changes_frame() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(AnimationEditorKind::DopeSheet, dope_sheet_snapshot(), &mut atlas);
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };
    let at = point(x_of(30.0), row_y(1));

    let commands = send_events(
        &mut region,
        &mut atlas,
        &[
            press_button(at, LogicalPointerButton::Secondary, shift),
            release_button(at, LogicalPointerButton::Secondary),
        ],
    );

    assert!(
        commands.iter().any(|command| matches!(
            command,
            RegionCommand::SetProperty { field, value: ShownValue::Whole(30), .. }
                if field.path() == FRAME_CURRENT_PATH
        )),
        "shift+RIGHTMOUSE sets the current frame in Dopesheet: {commands:?}"
    );

    Ok(())
}
