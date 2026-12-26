use std::time::{Duration, Instant};

use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::media_editors::media_editor_operators::{
    MediaEditorOperator, STRIP_CONTROL_PREFIX, channel_lock_control, channel_mute_control,
};
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{
    FrameTiming, MediaContent, MediaEditorSnapshot, MediaHeaderShown, SequencerChannel, SequencerStrip, ShownRegions,
    ShownStripKind, SidebarTab, StripColourTag, ToolButton,
};
use melyth_interface::media_editors::media_geometry::{
    CHANNEL_COLUMN_WIDTH_POINTS, CHANNEL_HEIGHT_POINTS, FOOTER_HEIGHT_POINTS, HEADER_HEIGHT_POINTS, SCRUB_HEIGHT_POINTS,
};
use melyth_interface::media_editors::media_popover_kind::MediaPopover;
use melyth_interface::media_editors::sequencer_preview_snapshot::SequencerViewShown;
use melyth_interface::popup::hosted_key::HostedPopoverOpening;
use melyth_interface::timeline::playback_state::PlaybackState;
use melyth_interface::timeline::timeline_operators::{
    FRAME_CURRENT_PATH, JUMP_TO_END, JUMP_TO_START, PLAY, PLAY_REVERSE, TOGGLE_AUTO_KEYING, TimelineOperation,
    USE_PREVIEW_RANGE_PATH,
};
use melyth_interface_draw::draw_list::{DrawItem, TextFace};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::laid_out_media_region::{REGION_VIEW, TestOutcome, load_system_atlas, point, region_with, target, texts_in};
use melyth_interface::hit_path::pressed_operation::PressedOperation;

const ROWS_BOTTOM: f32 = 400.0;
const SCRUB_Y: f32 = HEADER_HEIGHT_POINTS + 0.5 * SCRUB_HEIGHT_POINTS;

fn sequencer_header() -> MediaEditorSnapshot {
    MediaEditorSnapshot {
        regions: ShownRegions::default(),
        editor_icon: "SEQUENCE".to_owned(),
        header: MediaHeaderShown {
            arrives: "#159".to_owned(),
            has_a_sequencer_scene: true,
            shows_markers: true,
            snaps: true,
            ..MediaHeaderShown::default()
        },
        tools: vec![ToolButton {
            title: "Blade".to_owned(),
            icon: "ops.sequencer.blade".to_owned(),
            arrives: Some("#159".to_owned()),
        }],
        sidebar_tabs: vec![
            SidebarTab { title: "Tool".to_owned(), tab: "sidebar.sequencer.tool".to_owned() },
            SidebarTab { title: "View".to_owned(), tab: "sidebar.sequencer.view".to_owned() },
        ],
        toolbar_tabs: Vec::new(),
        notice: None,
        content: MediaContent::default(),
        ..MediaEditorSnapshot::default()
    }
}

fn strip(id: &str, channel: u32, frame_start: f32, frame_end: f32, selected: bool) -> SequencerStrip {
    SequencerStrip {
        id: id.to_owned(),
        name: format!("Strip {id}"),
        kind: ShownStripKind::Movie,
        channel,
        frame_start,
        frame_end,
        selected,
        ..SequencerStrip::default()
    }
}

fn sequencer_with(strips: Vec<SequencerStrip>) -> MediaEditorSnapshot {
    sequencer_with_channels(strips, Vec::new())
}

fn sequencer_with_channels(strips: Vec<SequencerStrip>, channels: Vec<SequencerChannel>) -> MediaEditorSnapshot {
    MediaEditorSnapshot {
        content: MediaContent::Sequencer {
            timing: FrameTiming::default(),
            playback: PlaybackState::default(),
            strips: strips.into(),
            channels,
            channel_edits_arrive: None,
            view: SequencerViewShown::Timeline,
            preview: None,
        },
        ..sequencer_header()
    }
}

fn press_with(at: RegionPoint, button: LogicalPointerButton, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button, modifiers, clicks: 1 }
}

fn press(at: RegionPoint) -> RegionEvent {
    press_with(at, LogicalPointerButton::Primary, KeyModifiers::default())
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

fn centre_of(target: &HitTarget) -> RegionPoint {
    point(target.rect.x + 0.5 * target.rect.width, target.rect.y + 0.5 * target.rect.height)
}

fn centre_of_control(region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<RegionPoint> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    target(&laid.hits.targets, control_id).map(centre_of)
}

fn operators_in(commands: &[RegionCommand]) -> Vec<MediaEditorOperator> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation: PressedOperation::MediaEditor(operator) } => Some(operator.clone()),
            _ => None,
        })
        .collect()
}

fn click(region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas, at: RegionPoint) -> Vec<RegionCommand> {
    let mut commands = region.respond(&press(at)).commands;

    region.laid_out(&REGION_VIEW, atlas);
    commands.extend(region.respond(&release(at)).commands);
    region.laid_out(&REGION_VIEW, atlas);

    commands
}

#[test]
fn header_offers_editor_type_and_menus_and_shows_unbuilt_controls_disabled() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(sequencer_with(Vec::new()), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let header_targets: Vec<&HitTarget> =
        laid.hits.targets.iter().filter(|target| target.rect.max_y() <= HEADER_HEIGHT_POINTS).collect();

    for (control_id, enabled) in [
        ("menu.editor_type", true),
        ("menu.SEQUENCER_MT_view", true),
        ("menu.SEQUENCER_MT_select", true),
        ("menu.SEQUENCER_MT_strip", true),
        ("media.header_choices.view_type", true),
        ("arriving.#159.New", false),
        ("property.use_snap_sequencer", true),
        ("popover.SEQUENCER_PT_snapping", true),
    ] {
        let found = header_targets.iter().find(|target| target.control_id == control_id);
        assert_eq!(found.map(|target| target.enabled), Some(enabled), "{control_id}");
    }

    let menus: Vec<f32> = ["menu.SEQUENCER_MT_view", "menu.SEQUENCER_MT_select", "menu.SEQUENCER_MT_strip"]
        .iter()
        .filter_map(|control_id| target(&laid.hits.targets, control_id).map(|target| target.rect.x))
        .collect();

    assert!(menus.windows(2).all(|pair| pair[0] < pair[1]), "menus run left to right: {menus:?}");

    let overlays = target(&laid.hits.targets, "popover.SEQUENCER_PT_overlay")
        .map(|target| target.rect.max_x())
        .unwrap_or_default();

    assert!(overlays > 0.8 * REGION_VIEW.width_points, "the overlay popover ends the header, at {overlays}");

    Ok(())
}

fn header_targets(region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas) -> Vec<HitTarget> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.hits.targets.iter().filter(|target| target.rect.max_y() <= HEADER_HEIGHT_POINTS).cloned().collect()
}

#[test]
fn a_selection_change_leaves_every_header_control_where_it_was() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(sequencer_with(vec![strip("a", 1, 1.0, 51.0, false)]), &mut atlas);
    let before = header_targets(&mut region, &mut atlas);

    region.adopt(sequencer_with(vec![strip("a", 1, 1.0, 51.0, true)]));

    let after = header_targets(&mut region, &mut atlas);

    assert!(!before.is_empty(), "the header lays out its controls");
    assert_eq!(before, after);

    Ok(())
}

#[test]
fn pressing_a_menu_asks_the_host_to_open_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(sequencer_with(Vec::new()), &mut atlas);
    let at = centre_of_control(&mut region, &mut atlas, "menu.SEQUENCER_MT_select").ok_or("no select menu")?;

    let commands = region.respond(&press(at)).commands;
    let opens = PressedOperation::Menu { menu: "SEQUENCER_MT_select".to_owned() };

    assert_eq!(commands, vec![RegionCommand::RunOperator { operation: opens }]);

    Ok(())
}

#[test]
fn pressing_a_popover_button_opens_its_popover_below_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(sequencer_with(Vec::new()), &mut atlas);
    let at = centre_of_control(&mut region, &mut atlas, "popover.SEQUENCER_PT_overlay").ok_or("no overlay popover")?;
    let commands = region.respond(&press(at)).commands;

    assert!(matches!(
        commands.as_slice(),
        [RegionCommand::OpenHostedPopover {
            popover: HostedPopoverOpening::Media(MediaPopover::SequencerOverlays),
            below
        }] if below.contains(at)
    ));

    Ok(())
}

#[test]
fn hovering_a_disabled_control_names_its_arrival() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(sequencer_with(Vec::new()), &mut atlas);
    let at = centre_of_control(&mut region, &mut atlas, "arriving.#159.New").ok_or("no scene button")?;

    let reply = region.respond(&moved(at));
    let commands = region.respond(&press(at)).commands;

    assert_eq!(reply.tooltip.as_deref(), Some("New arrives with #159"));
    assert_eq!(region.hovered_tooltip(), Some("New arrives with #159"));
    assert!(commands.is_empty());

    Ok(())
}

#[test]
fn strips_sit_on_their_channel_and_frames_with_their_names() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(
        sequencer_with(vec![strip("a", 1, 1.0, 51.0, false), strip("b", 2, 60.0, 100.0, true)]),
        &mut atlas,
    );
    let range = region.view_range();
    let rows_width = REGION_VIEW.width_points - CHANNEL_COLUMN_WIDTH_POINTS;
    let x_of =
        |frame: f32| CHANNEL_COLUMN_WIDTH_POINTS + (frame - range.first) / (range.last - range.first) * rows_width;
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let first = target(&laid.hits.targets, &format!("{STRIP_CONTROL_PREFIX}a")).ok_or("no strip a")?;
    let second = target(&laid.hits.targets, &format!("{STRIP_CONTROL_PREFIX}b")).ok_or("no strip b")?;

    assert!((first.rect.x - x_of(1.0)).abs() < 0.01, "strip a starts at {}", first.rect.x);
    assert!((first.rect.max_x() - x_of(51.0)).abs() < 0.01, "strip a ends at {}", first.rect.max_x());
    assert!(first.rect.max_y() <= ROWS_BOTTOM && first.rect.y >= ROWS_BOTTOM - CHANNEL_HEIGHT_POINTS);
    assert!(second.rect.max_y() <= ROWS_BOTTOM - CHANNEL_HEIGHT_POINTS);
    assert!(second.rect.y >= ROWS_BOTTOM - 2.0 * CHANNEL_HEIGHT_POINTS);

    let texts = texts_in(&mut region, &mut atlas);

    assert!(texts.contains(&"Strip a | 50".to_owned()), "{texts:?}");
    assert!(texts.contains(&"Channel 1".to_owned()));

    Ok(())
}

#[test]
fn pressing_a_strip_selects_it_and_a_background_click_deselects_every_strip() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(
        sequencer_with(vec![strip("7", 1, 1.0, 51.0, false), strip("8", 2, 60.0, 100.0, true)]),
        &mut atlas,
    );
    let on_a = centre_of_control(&mut region, &mut atlas, &format!("{STRIP_CONTROL_PREFIX}7")).ok_or("no strip 7")?;
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };

    let clicked = operators_in(&click(&mut region, &mut atlas, on_a));
    let extended = operators_in(&region.respond(&press_with(on_a, LogicalPointerButton::Primary, shift)).commands);

    region.respond(&release(on_a));

    let empty = point(1100.0, ROWS_BOTTOM - 3.5 * CHANNEL_HEIGHT_POINTS);
    let cleared = operators_in(&click(&mut region, &mut atlas, empty));

    assert_eq!(
        clicked,
        vec![MediaEditorOperator::SelectStrip { strip: "7".to_owned(), extend: false }],
        "a click runs sequencer.select with deselect_all, as the Sequencer keymap's leftmouse.click row does \
         (scripts/presets/keyconfig/keymap_data/melyth_default.py:3116, sequencer_select.cc:1393)"
    );
    assert_eq!(
        extended,
        vec![MediaEditorOperator::SelectStrip { strip: "7".to_owned(), extend: true }],
        "a shift-click runs sequencer.select with toggle, as the leftmouse.click.shift row does \
         (melyth_default.py:3116)"
    );
    assert_eq!(
        cleared,
        vec![MediaEditorOperator::DeselectAllStrips],
        "a click on empty timeline runs sequencer.select with deselect_all and no strip, which \
         sequencer_select.cc:476 turns into deselect all"
    );

    Ok(())
}

#[test]
fn dragging_a_strip_runs_the_move_and_draws_the_drag_where_the_pointer_is() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(sequencer_with(vec![strip("7", 1, 1.0, 51.0, true)]), &mut atlas);
    let control = format!("{STRIP_CONTROL_PREFIX}7");
    let rect_of = |region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas| {
        let laid = region.laid_out(&REGION_VIEW, atlas);

        target(&laid.hits.targets, &control).map(|target| target.rect)
    };
    let before = rect_of(&mut region, &mut atlas).ok_or("no strip")?;
    let on_strip = point(before.x + 0.5 * before.width, before.y + 0.5 * before.height);
    let dragged = point(on_strip.x + 120.0, on_strip.y - CHANNEL_HEIGHT_POINTS);

    region.respond(&press(on_strip));
    region.respond(&moved(dragged));

    let during = rect_of(&mut region, &mut atlas).ok_or("no strip")?;
    let released = operators_in(&region.respond(&release(dragged)).commands);
    let moved_up_one_channel = matches!(
        released.first(),
        Some(MediaEditorOperator::MoveStrips { frames, channels: 1 }) if *frames > 0
    );

    assert!(
        during.x > before.x && during.y < before.y,
        "transform.seq_slide moves the strip under the pointer while it is dragged \
         (editors/transform/transform_convert_sequencer.cc:700-707), so the drawn strip follows it: \
         {before:?} then {during:?}"
    );
    assert!(
        moved_up_one_channel,
        "the release runs transform.seq_slide with the frame and channel offset the drag made \
         (transform_convert_sequencer.cc:700-707): {released:?}"
    );

    Ok(())
}

#[test]
fn dragging_a_locked_strip_runs_no_move() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let locked = SequencerStrip { locked: true, ..strip("7", 1, 1.0, 51.0, true) };
    let mut region = region_with(sequencer_with(vec![locked]), &mut atlas);
    let on_strip = centre_of_control(&mut region, &mut atlas, &format!("{STRIP_CONTROL_PREFIX}7")).ok_or("no strip")?;
    let dragged = point(on_strip.x + 120.0, on_strip.y);

    region.respond(&press(on_strip));
    region.respond(&moved(dragged));

    let released = operators_in(&region.respond(&release(dragged)).commands);

    assert!(
        !released.iter().any(|operator| matches!(operator, MediaEditorOperator::MoveStrips { .. })),
        "transform_is_locked (sequencer/intern/strip_transform.cc:49-56) keeps a locked strip out of the \
         transform, so dragging one moves nothing: {released:?}"
    );

    Ok(())
}

#[test]
fn scrubbing_the_ruler_sets_the_current_frame_as_one_gesture() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(sequencer_with(Vec::new()), &mut atlas);
    let range = region.view_range();
    let rows_width = REGION_VIEW.width_points - CHANNEL_COLUMN_WIDTH_POINTS;
    let x_of =
        |frame: f32| CHANNEL_COLUMN_WIDTH_POINTS + (frame - range.first) / (range.last - range.first) * rows_width;

    let first = region.respond(&press(point(x_of(40.0), SCRUB_Y))).commands;
    let second = region.respond(&moved(point(x_of(80.0), SCRUB_Y))).commands;

    region.respond(&release(point(x_of(80.0), SCRUB_Y)));

    let frames: Vec<(i64, Option<u64>)> = first
        .iter()
        .chain(&second)
        .filter_map(|command| match command {
            RegionCommand::SetProperty { field: path, value: ShownValue::Whole(frame), gesture }
                if path == FRAME_CURRENT_PATH =>
            {
                Some((*frame, *gesture))
            }
            _ => None,
        })
        .collect();

    assert_eq!(frames.iter().map(|(frame, _)| *frame).collect::<Vec<_>>(), vec![40, 80]);
    assert!(frames[0].1.is_some() && frames[0].1 == frames[1].1);

    Ok(())
}

#[test]
fn scrolling_zooms_and_middle_dragging_pans() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(sequencer_with(Vec::new()), &mut atlas);
    let before = region.view_range();

    region.respond(&RegionEvent::Scrolled { point: point(600.0, 200.0), delta_x_points: 0.0, delta_y_points: 30.0 });

    let zoomed = region.view_range();

    region.respond(&press_with(point(600.0, 200.0), LogicalPointerButton::Middle, KeyModifiers::default()));
    region.respond(&moved(point(700.0, 150.0)));
    region.respond(&release(point(700.0, 150.0)));

    let panned = region.view_range();

    assert!(zoomed.span() < before.span(), "zoomed {} from {}", zoomed.span(), before.span());
    assert!(panned.first < zoomed.first, "dragging right shows earlier frames");
    assert!((panned.span() - zoomed.span()).abs() < 0.001);
    assert_eq!(region.channel_scroll_points(), 0.0, "dragging down cannot go below channel 1");

    Ok(())
}

#[test]
fn the_sidebar_shows_its_tabs_and_panels_and_switches_tab_locally() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = sequencer_with(Vec::new());

    snapshot.regions.sidebar = true;

    let mut region = region_with(snapshot, &mut atlas);

    assert_eq!(region.sidebar_tab(), "sidebar.sequencer.tool");

    let at = centre_of_control(&mut region, &mut atlas, "sidebar_tab.sidebar.sequencer.view").ok_or("no view tab")?;
    let commands = click(&mut region, &mut atlas, at);
    let shown_tab = region.sidebar_tab().to_owned();
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let sidebar_left = REGION_VIEW.width_points - 280.0;
    let panel_headers = laid
        .hits
        .targets
        .iter()
        .filter(|target| target.rect.x >= sidebar_left && target.rect.max_x() < REGION_VIEW.width_points - 26.0);

    assert!(commands.is_empty());
    assert_eq!(shown_tab, "sidebar.sequencer.view");
    assert!(panel_headers.count() > 0, "the View tab's panels are laid out in the sidebar");

    Ok(())
}

#[test]
fn operator_ids_read_back_as_the_same_operator() {
    for operator in [
        MediaEditorOperator::OpenMenu { menu_id: "CLIP_MT_track".to_owned() },
        MediaEditorOperator::SelectStrip { strip: "7".to_owned(), extend: false },
        MediaEditorOperator::SelectStrip { strip: "7".to_owned(), extend: true },
        MediaEditorOperator::DeselectAllStrips,
        MediaEditorOperator::MoveStrips { frames: 10, channels: -1 },
        MediaEditorOperator::SetChannelMute { channel: 3, muted: true },
        MediaEditorOperator::SetChannelLock { channel: 3, locked: false },
        MediaEditorOperator::ToggleSnapSequencer,
        MediaEditorOperator::ToggleShowOverlayFrame,
        MediaEditorOperator::ResetOverlayFrame,
        MediaEditorOperator::AddMarker,
    ] {
        assert_eq!(MediaEditorOperator::parse(&operator.operator_id()), Some(operator));
    }
}

#[test]
fn laying_out_two_hundred_strips_takes_under_a_millisecond() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let strips: Vec<SequencerStrip> = (0..200)
        .map(|index| {
            strip(&index.to_string(), 1 + index % 6, (index * 7) as f32, (index * 7 + 30) as f32, index % 3 == 0)
        })
        .collect();
    let mut snapshot = sequencer_with(strips);

    snapshot.regions = ShownRegions { toolbar: true, sidebar: true, footer: true, ..ShownRegions::default() };

    let mut region = region_with(snapshot.clone(), &mut atlas);
    let mut layouts = Vec::new();

    for step in 0..40 {
        if let MediaContent::Sequencer { timing, .. } = &mut snapshot.content {
            timing.current_frame = (step * 5) as f32;
        }

        region.adopt(snapshot.clone());

        let started = Instant::now();

        region.laid_out(&REGION_VIEW, &mut atlas);
        layouts.push(started.elapsed());
    }

    layouts.sort();

    let median = layouts[layouts.len() / 2];

    println!("median layout of 200 strips: {median:?}");

    assert!(median < Duration::from_millis(1), "layout took {median:?}");

    Ok(())
}

fn footer_snapshot() -> MediaEditorSnapshot {
    let mut snapshot = sequencer_with(Vec::new());

    snapshot.regions.footer = true;

    snapshot
}

#[test]
fn the_footer_sits_at_the_bottom_with_the_playback_controls() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(footer_snapshot(), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let footer_top = REGION_VIEW.height_points - FOOTER_HEIGHT_POINTS;

    for control_id in [
        "popup.TIME_PT_playback",
        TOGGLE_AUTO_KEYING,
        "popup.TIME_PT_auto_keyframing",
        JUMP_TO_START,
        PLAY_REVERSE,
        PLAY,
        JUMP_TO_END,
        "screen.time_jump:backward",
        "screen.time_jump:forward",
        "popup.TIME_PT_jump",
        "tool_settings.use_snap_playhead",
        FRAME_CURRENT_PATH,
        USE_PREVIEW_RANGE_PATH,
        "scene.frame_start",
        "scene.frame_end",
    ] {
        let found = target(&laid.hits.targets, control_id).ok_or(format!("missing {control_id}"))?;
        assert!(found.rect.y >= footer_top && found.rect.max_y() <= REGION_VIEW.height_points, "{control_id}");
    }

    let mut on_top = footer_snapshot();

    on_top.regions.footer_on_top = true;
    region.adopt(on_top);

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let play = target(&laid.hits.targets, PLAY).ok_or("no play")?;

    assert!(play.rect.y >= HEADER_HEIGHT_POINTS && play.rect.max_y() <= HEADER_HEIGHT_POINTS + FOOTER_HEIGHT_POINTS);

    Ok(())
}

#[test]
fn footer_buttons_run_operators_open_popups_and_edit_frames() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(footer_snapshot(), &mut atlas);

    let play = centre_of_control(&mut region, &mut atlas, PLAY).ok_or("no play")?;
    let played = click(&mut region, &mut atlas, play);
    let playback = centre_of_control(&mut region, &mut atlas, "popup.TIME_PT_playback").ok_or("no playback")?;
    let popped = click(&mut region, &mut atlas, playback);
    let preview = centre_of_control(&mut region, &mut atlas, USE_PREVIEW_RANGE_PATH).ok_or("no preview toggle")?;
    let flipped = click(&mut region, &mut atlas, preview);
    let start = centre_of_control(&mut region, &mut atlas, "scene.frame_start").ok_or("no start field")?;

    region.respond(&press(start));
    region.laid_out(&REGION_VIEW, &mut atlas);
    region.respond(&moved(point(start.x + 40.0, start.y)));

    let dragged = region.respond(&moved(point(start.x + 80.0, start.y))).commands;

    region.respond(&release(point(start.x + 80.0, start.y)));

    assert_eq!(
        played,
        vec![RegionCommand::RunOperator { operation: PressedOperation::Timeline(TimelineOperation::Play) }]
    );
    assert!(
        matches!(popped.as_slice(), [RegionCommand::OpenPopup { popup, .. }] if popup.id() == "TIME_PT_playback"),
        "{popped:?}"
    );
    assert_eq!(
        flipped,
        vec![RegionCommand::SetProperty {
            field: USE_PREVIEW_RANGE_PATH.to_owned().into(),
            value: ShownValue::Flag(true),
            gesture: None
        }]
    );
    assert!(
        dragged.iter().any(|command| matches!(
            command,
            RegionCommand::SetProperty { field: path, value: ShownValue::Whole(frame), gesture: Some(_) }
                if path == "scene.frame_start" && *frame > 1
        )),
        "{dragged:?}"
    );

    Ok(())
}

#[test]
fn hovering_a_footer_control_shows_its_tooltip() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(footer_snapshot(), &mut atlas);
    let at = centre_of_control(&mut region, &mut atlas, "screen.time_jump:forward").ok_or("no time jump")?;

    let reply = region.respond(&moved(at));

    assert_eq!(reply.tooltip.as_deref(), Some("Jump Time Forward"));
    assert_eq!(region.hovered_tooltip(), Some("Jump Time Forward"));

    Ok(())
}

#[test]
fn sidebar_tabs_are_drawn_as_downward_text() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = sequencer_with(Vec::new());

    snapshot.regions.sidebar = true;

    let mut region = region_with(snapshot, &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let tab = target(&laid.hits.targets, "sidebar_tab.sidebar.sequencer.view").ok_or("no view tab")?;
    let label = laid
        .draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::StyledText(styled) if styled.run.text == "View" => Some(styled),
            _ => None,
        })
        .ok_or("no sideways View label")?;

    assert_eq!(label.quarter_turns, 1, "a region on the right turns its tab text down (interface_panel.cc:1608)");
    assert_eq!(label.face, TextFace::Interface);
    assert!(tab.rect.contains(label.run.baseline_origin) || label.run.baseline_origin.y <= tab.rect.max_y());
    assert!(label.run.baseline_origin.x > tab.rect.x && label.run.baseline_origin.x < tab.rect.max_x());

    Ok(())
}

#[test]
fn control_scroll_and_pinch_zoom_and_shift_scroll_moves_channels() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(sequencer_with(Vec::new()), &mut atlas);
    let at = point(600.0, 200.0);
    let control = KeyModifiers { control: true, ..KeyModifiers::default() };
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };
    let before = region.view_range();

    region.respond(&RegionEvent::ModifiedScroll {
        point: at,
        delta_x_points: 0.0,
        delta_y_points: 20.0,
        modifiers: control,
    });

    let zoomed = region.view_range();

    region.respond(&RegionEvent::Magnified { point: at, scale_delta: -0.5 });

    let pinched_out = region.view_range();

    region.respond(&RegionEvent::ModifiedScroll {
        point: at,
        delta_x_points: 0.0,
        delta_y_points: 60.0,
        modifiers: shift,
    });

    assert!(zoomed.span() < before.span());
    assert!((pinched_out.span() - 2.0 * zoomed.span()).abs() < 0.01, "{} vs {}", pinched_out.span(), zoomed.span());
    assert_eq!(region.channel_scroll_points(), 60.0);

    Ok(())
}

#[test]
fn the_auto_keying_popover_takes_presses_whether_or_not_auto_keying_is_on() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(footer_snapshot(), &mut atlas);
    let popover = "popup.TIME_PT_auto_keyframing";
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);

    assert_eq!(target(&laid.hits.targets, popover).map(|found| found.enabled), Some(true));

    let mut keying = footer_snapshot();

    if let MediaContent::Sequencer { playback, .. } = &mut keying.content {
        playback.auto_keying = true;
    }

    region.adopt(keying);

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);

    assert_eq!(target(&laid.hits.targets, popover).map(|found| found.enabled), Some(true));

    Ok(())
}

#[test]
fn an_unselected_strip_reads_in_black_and_a_muted_one_in_grey() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut muted = strip("muted", 1, 10.0, 30.0, false);

    muted.muted = true;

    let strips = vec![strip("idle", 2, 10.0, 30.0, false), strip("picked", 3, 10.0, 30.0, true), muted];
    let mut region = region_with(sequencer_with(strips), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let colour_of = |name: &str| {
        laid.draw.items.iter().find_map(|drawn| match drawn {
            DrawItem::Text(run) if run.text.starts_with(name) => Some(run.colour),
            _ => None,
        })
    };
    let idle = colour_of("Strip idle").ok_or("no idle strip label")?;
    let picked = colour_of("Strip picked").ok_or("no selected strip label")?;
    let quiet = colour_of("Strip muted").ok_or("no muted strip label")?;

    assert_eq!((idle.red, idle.green, idle.blue, idle.alpha), (0.0, 0.0, 0.0, 1.0));
    assert_eq!((picked.red, picked.green, picked.blue, picked.alpha), (1.0, 1.0, 1.0, 1.0));
    assert!(quiet.red > 0.7 && quiet.red < 0.8, "a muted strip reads grey, got {}", quiet.red);
    assert!((quiet.alpha - 0.66).abs() < 0.01, "a muted strip's label is dimmed, got {}", quiet.alpha);

    Ok(())
}

fn channel(index: u32, name: &str, muted: bool, locked: bool) -> SequencerChannel {
    SequencerChannel { index, name: name.to_owned(), muted, locked }
}

fn strip_outline(region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas, id: &str) -> Option<Rgba> {
    let laid = region.laid_out(&REGION_VIEW, atlas);
    let rect = target(&laid.hits.targets, &format!("{STRIP_CONTROL_PREFIX}{id}"))?.rect;

    laid.draw.items.iter().find_map(|drawn| match drawn {
        DrawItem::RoundBox(shape) if shape.rect == rect => Some(shape.outline),
        _ => None,
    })
}

fn strip_fill(region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas, id: &str) -> Option<Rgba> {
    let laid = region.laid_out(&REGION_VIEW, atlas);
    let rect = target(&laid.hits.targets, &format!("{STRIP_CONTROL_PREFIX}{id}"))?.rect;

    laid.draw.items.iter().find_map(|drawn| match drawn {
        DrawItem::RoundBox(shape) if shape.rect == rect => Some(shape.fill_top),
        _ => None,
    })
}

#[test]
fn channel_rows_name_their_channel_and_carry_its_mute_and_lock() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(
        sequencer_with_channels(vec![strip("a", 2, 1.0, 51.0, false)], vec![channel(2, "Dialogue", true, false)]),
        &mut atlas,
    );
    let texts = texts_in(&mut region, &mut atlas);

    assert!(texts.contains(&"Dialogue".to_owned()), "the channel's own name is drawn: {texts:?}");
    assert!(texts.contains(&"Channel 1".to_owned()), "an unnamed channel keeps the default name: {texts:?}");

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let mute = target(&laid.hits.targets, &channel_mute_control(2)).ok_or("no channel mute")?;
    let lock = target(&laid.hits.targets, &channel_lock_control(2)).ok_or("no channel lock")?;

    assert!(mute.enabled, "channel mute is reachable when the editor holds its state");
    assert!(lock.rect.x > mute.rect.x, "the lock sits right of the mute, as the reference draws them");
    assert_eq!(mute.tooltip.as_deref(), Some("Unmute channel 2"));
    assert_eq!(lock.tooltip.as_deref(), Some("Lock channel 2"));

    let icons: Vec<String> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) if mark.rect.x < CHANNEL_COLUMN_WIDTH_POINTS => Some(mark.icon.clone()),
            _ => None,
        })
        .collect();

    assert!(icons.contains(&"CHECKBOX_DEHLT".to_owned()), "a muted channel shows the emptied checkbox: {icons:?}");
    assert!(icons.contains(&"UNLOCKED".to_owned()), "an unlocked channel shows the open padlock: {icons:?}");

    Ok(())
}

#[test]
fn clicking_a_channels_mute_and_lock_runs_the_channel_flag_operator() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(
        sequencer_with_channels(vec![strip("7", 2, 1.0, 51.0, false)], vec![channel(2, "Dialogue", true, false)]),
        &mut atlas,
    );
    let on_mute = centre_of_control(&mut region, &mut atlas, &channel_mute_control(2)).ok_or("no mute")?;
    let on_lock = centre_of_control(&mut region, &mut atlas, &channel_lock_control(2)).ok_or("no lock")?;
    let muted = operators_in(&click(&mut region, &mut atlas, on_mute));
    let locked = operators_in(&click(&mut region, &mut atlas, on_lock));

    assert_eq!(
        muted,
        vec![MediaEditorOperator::SetChannelMute { channel: 2, muted: false }],
        "the channel widget flips the flag it shows, as draw_channel_widget_mute does \
         (editors/space_sequencer/sequencer_channels_draw.cc): {muted:?}"
    );
    assert_eq!(
        locked,
        vec![MediaEditorOperator::SetChannelLock { channel: 2, locked: true }],
        "an unlocked channel's widget locks it: {locked:?}"
    );

    Ok(())
}

#[test]
fn a_colour_tag_replaces_the_strips_kind_colour() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let tagged = SequencerStrip { colour_tag: StripColourTag::Colour04, ..strip("7", 1, 1.0, 51.0, false) };
    let mut with_tag = region_with(sequencer_with(vec![tagged]), &mut atlas);
    let mut without = region_with(sequencer_with(vec![strip("7", 1, 1.0, 51.0, false)]), &mut atlas);
    let tagged_fill = strip_fill(&mut with_tag, &mut atlas, "7").ok_or("no tagged strip")?;
    let kind_fill = strip_fill(&mut without, &mut atlas, "7").ok_or("no strip")?;

    assert!(
        (tagged_fill.red - 0x5c as f32 / 255.0).abs() < 0.01
            && (tagged_fill.green - 0x99 as f32 / 255.0).abs() < 0.01
            && (tagged_fill.blue - 0x5c as f32 / 255.0).abs() < 0.01,
        "color3ubv_from_seq takes btheme->strip_color[color_tag] before the strip type \
         (editors/space_sequencer/sequencer_timeline_draw.cc:296-306), and Color 04 is 0x5c995c \
         (release/datafiles/userdef/userdef_default_theme.c:928-956): {tagged_fill:?}"
    );
    assert_ne!(tagged_fill, kind_fill, "an untagged strip keeps its kind's colour");

    Ok(())
}

#[test]
fn an_effect_strips_colour_is_the_effect_colour_with_its_hue_offset() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let plain = SequencerStrip { kind: ShownStripKind::Effect, ..strip("7", 1, 1.0, 51.0, false) };
    let shifted = SequencerStrip { hue_offset_turns: 0.16, ..plain.clone() };
    let mut without = region_with(sequencer_with(vec![plain]), &mut atlas);
    let mut with_offset = region_with(sequencer_with(vec![shifted]), &mut atlas);
    let plain_fill = strip_fill(&mut without, &mut atlas, "7").ok_or("no strip")?;
    let shifted_fill = strip_fill(&mut with_offset, &mut atlas, "7").ok_or("no strip")?;

    assert_ne!(
        plain_fill, shifted_fill,
        "rgb_byte_set_hue_float_offset shifts the effect colour's hue by the type's own offset, 0.16 for \
         ALPHAOVER (sequencer_timeline_draw.cc:366-412)"
    );
    assert!(
        (plain_fill.alpha - shifted_fill.alpha).abs() < f32::EPSILON,
        "the hue offset leaves the alpha alone: {plain_fill:?} then {shifted_fill:?}"
    );

    Ok(())
}

#[test]
fn a_strip_takes_the_mute_and_lock_of_its_channel() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut muted = region_with(
        sequencer_with_channels(vec![strip("a", 1, 1.0, 51.0, true)], vec![channel(1, "", true, true)]),
        &mut atlas,
    );
    let mut plain = region_with(sequencer_with(vec![strip("a", 1, 1.0, 51.0, true)]), &mut atlas);
    let muted_fill = strip_fill(&mut muted, &mut atlas, "a").ok_or("no muted strip")?;
    let plain_fill = strip_fill(&mut plain, &mut atlas, "a").ok_or("no strip")?;

    assert!(muted_fill.alpha < plain_fill.alpha, "a strip on a muted channel is drawn faded");

    Ok(())
}

#[test]
fn the_active_strip_takes_a_darker_outline_while_it_is_not_selected() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let active_only = SequencerStrip { active: true, ..strip("a", 1, 1.0, 51.0, false) };
    let active_selected = SequencerStrip { active: true, ..strip("b", 2, 1.0, 51.0, true) };
    let idle = strip("c", 3, 1.0, 51.0, false);
    let mut region = region_with(sequencer_with(vec![active_only, active_selected, idle]), &mut atlas);
    let unselected = strip_outline(&mut region, &mut atlas, "a").ok_or("no active strip")?;
    let selected = strip_outline(&mut region, &mut atlas, "b").ok_or("no active selected strip")?;
    let background = strip_outline(&mut region, &mut atlas, "c").ok_or("no idle strip")?;

    assert!(
        unselected.red < selected.red && unselected.green < selected.green && unselected.blue < selected.blue,
        "the active strip's outline is shaded down while it is not selected: {unselected:?} against {selected:?}"
    );
    assert!(unselected.alpha > 0.0, "the outline is still drawn");
    assert!(
        background != unselected && background.red <= unselected.red && background.alpha > 0.0,
        "an idle strip takes the sequencer background shaded down, which the reference's own dark \
         background clamps to black: {background:?} against {unselected:?}"
    );

    Ok(())
}

#[test]
fn sequencer_key_bindings_route_to_media_editor_operators() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(sequencer_with(vec![strip("a", 1, 1.0, 51.0, false)]), &mut atlas);
    let shifted = KeyModifiers { shift: true, ..KeyModifiers::default() };

    let snap_reply = region.respond(&RegionEvent::KeyPressed { key: "tab".to_owned(), modifiers: shifted });

    assert_eq!(operators_in(&snap_reply.commands), vec![MediaEditorOperator::ToggleSnapSequencer]);

    let overlay_toggle_reply = region.respond(&RegionEvent::KeyPressed { key: "o".to_owned(), modifiers: shifted });

    assert_eq!(operators_in(&overlay_toggle_reply.commands), vec![MediaEditorOperator::ToggleShowOverlayFrame]);

    let overlay_reset_reply =
        region.respond(&RegionEvent::KeyPressed { key: "o".to_owned(), modifiers: KeyModifiers::default() });

    assert_eq!(operators_in(&overlay_reset_reply.commands), vec![MediaEditorOperator::ResetOverlayFrame]);

    let marker_reply =
        region.respond(&RegionEvent::KeyPressed { key: "m".to_owned(), modifiers: KeyModifiers::default() });

    assert_eq!(operators_in(&marker_reply.commands), vec![MediaEditorOperator::AddMarker]);

    Ok(())
}

#[test]
fn a_view_limited_to_its_contents_scrolls_no_further_than_one_channel_above_them() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let free = sequencer_with(vec![strip("a", 20, 1.0, 50.0, false)]);
    let mut limited = free.clone();
    let mut region = region_with(free, &mut atlas);
    let far = RegionEvent::ModifiedScroll {
        point: point(600.0, 200.0),
        delta_x_points: 0.0,
        delta_y_points: 10_000.0,
        modifiers: KeyModifiers { shift: true, ..KeyModifiers::default() },
    };

    region.respond(&far);

    let unlimited = region.channel_scroll_points();

    if let MediaContent::Sequencer { timing, .. } = &mut limited.content {
        timing.clamps_view = true;
    }

    region.adopt(limited);

    let held = region.channel_scroll_points();

    region.respond(&far);
    assert_eq!(unlimited - held, (128.0 - 21.0) * CHANNEL_HEIGHT_POINTS);
    assert_eq!(region.channel_scroll_points(), held);

    Ok(())
}
