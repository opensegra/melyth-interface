use melyth_interface::animation_editors::animation_popover_kind::AnimationPopover;
use melyth_interface::animation_editors::editor_colours::outside_scene_strip_colour;
use melyth_interface::popup::hosted_key::HostedPopoverOpening;
use std::time::{Duration, Instant};

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::animation_editors::animation_snapshot::FrameRange;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{
    KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply,
};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::timeline::timeline_operators::TimelinePopup;
use melyth_interface::timeline::timeline_operators::{
    AUTO_KEYING_POPOVER, EDITOR_TYPE_MENU, FRAME_CURRENT_PATH, JUMP_TO_END, JUMP_TO_NEXT_KEY, JUMP_TO_PREVIOUS_KEY,
    JUMP_TO_START, KEY_ICON, MARKER_MENU, OVERLAYS_POPOVER, PAUSE_ICON, PLAY, PLAY_ICON, PLAY_REVERSE,
    PLAYBACK_POPOVER, PLAYHEAD_SNAPPING_POPOVER, SELECTED_KEY_ICON, SNAP_PLAYHEAD_OFF_ICON, SNAP_PLAYHEAD_ON_ICON,
    TIME_JUMP_BACKWARD, TIME_JUMP_FORWARD, TIME_JUMP_POPOVER, TIMELINE_ICONS, TOGGLE_AUTO_KEYING, TOGGLE_OVERLAYS,
    TOGGLE_SNAP_PLAYHEAD, TimelineOperation, USE_PREVIEW_RANGE_PATH, VIEW_MENU,
};
use melyth_interface::timeline::timeline_region::TimelineRegion;
use melyth_interface::timeline::timeline_snapshot::{MarkedKey, TimelineSnapshot};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::frame_ruler::frame_steps::{major_step_frames, minor_step_frames};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 160.0, scroll_y_points: 0.0 };
const RULER_Y: f32 = 36.0;
const SPACER_PAD_POINTS: f32 = 8.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn keyed_snapshot() -> TimelineSnapshot {
    TimelineSnapshot {
        current_frame: 1.0,
        frame_start: 1,
        frame_end: 250,
        key_frames: vec![
            MarkedKey { frame: 1.0, selected: false },
            MarkedKey { frame: 40.0, selected: true },
            MarkedKey { frame: 120.0, selected: false },
        ],
        view_range: Some(FrameRange { first: 0.0, last: 240.0 }),
        ..TimelineSnapshot::default()
    }
}

fn region_with(snapshot: TimelineSnapshot, atlas: &mut GlyphAtlas) -> TimelineRegion {
    let mut region = TimelineRegion::new();

    region.adopt(snapshot);
    region.laid_out(&REGION_VIEW, atlas);

    region
}

fn point(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn press(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerPressed {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    }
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

fn centre_of(region: &mut TimelineRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<RegionPoint> {
    let laid = region.laid_out(&REGION_VIEW, atlas);
    let target = laid.hits.targets.iter().find(|target| target.control_id == control_id)?;

    Some(point(target.rect.x + 0.5 * target.rect.width, target.rect.y + 0.5 * target.rect.height))
}

fn click(region: &mut TimelineRegion, atlas: &mut GlyphAtlas, at: RegionPoint) -> Vec<RegionCommand> {
    let mut commands = region.respond(&press(at)).commands;

    region.laid_out(&REGION_VIEW, atlas);
    commands.extend(region.respond(&release(at)).commands);
    region.laid_out(&REGION_VIEW, atlas);

    commands
}

fn icons_in(region: &mut TimelineRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Icon(mark) => Some(mark.icon.clone()),
            _ => None,
        })
        .collect()
}

fn frame_commands(reply: &RegionReply) -> Vec<(i64, Option<u64>)> {
    reply
        .commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::SetProperty { field: path, value: ShownValue::Whole(frame), gesture }
                if path == FRAME_CURRENT_PATH =>
            {
                Some((*frame, *gesture))
            }
            _ => None,
        })
        .collect()
}

fn x_of_frame(region: &TimelineRegion, frame: f32) -> f32 {
    let range = region.view_range();

    (frame - range.first) / (range.last - range.first) * REGION_VIEW.width_points
}

#[test]
fn header_offers_every_transport_operator_and_frame_field() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let control_ids: Vec<&str> = laid.hits.targets.iter().map(|target| target.control_id.as_str()).collect();

    for expected in [
        TOGGLE_AUTO_KEYING,
        JUMP_TO_START,
        JUMP_TO_PREVIOUS_KEY,
        PLAY_REVERSE,
        PLAY,
        JUMP_TO_NEXT_KEY,
        JUMP_TO_END,
        FRAME_CURRENT_PATH,
        USE_PREVIEW_RANGE_PATH,
        "scene.frame_start",
        "scene.frame_end",
    ] {
        assert!(control_ids.contains(&expected), "missing {expected} in {control_ids:?}");
    }

    assert!(laid.hits.targets.iter().all(|target| target.rect.max_y() <= 26.0));

    Ok(())
}

#[test]
fn transport_buttons_run_their_operators_on_release() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);

    for operation in [
        TimelineOperation::JumpToStart,
        TimelineOperation::JumpToPreviousKey,
        TimelineOperation::PlayReverse,
        TimelineOperation::Play,
        TimelineOperation::JumpToNextKey,
        TimelineOperation::JumpToEnd,
        TimelineOperation::ToggleAutoKeying,
    ] {
        let at = centre_of(&mut region, &mut atlas, operation.operator_id()).ok_or("button not laid out")?;
        let commands = click(&mut region, &mut atlas, at);

        assert_eq!(commands, vec![RegionCommand::RunOperator { operation: PressedOperation::Timeline(operation) }]);
    }

    Ok(())
}

#[test]
fn header_lays_out_controls_in_the_reference_order() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let rect_of = |control_id: &str| {
        laid.hits.targets.iter().find(|target| target.control_id == control_id).map(|target| target.rect)
    };
    let order = [
        EDITOR_TYPE_MENU,
        VIEW_MENU,
        MARKER_MENU,
        PLAYBACK_POPOVER,
        TOGGLE_AUTO_KEYING,
        AUTO_KEYING_POPOVER,
        JUMP_TO_START,
        JUMP_TO_PREVIOUS_KEY,
        PLAY_REVERSE,
        PLAY,
        JUMP_TO_NEXT_KEY,
        JUMP_TO_END,
        TIME_JUMP_BACKWARD,
        TIME_JUMP_FORWARD,
        TIME_JUMP_POPOVER,
        TOGGLE_SNAP_PLAYHEAD,
        PLAYHEAD_SNAPPING_POPOVER,
        FRAME_CURRENT_PATH,
        USE_PREVIEW_RANGE_PATH,
        "scene.frame_start",
        "scene.frame_end",
        TOGGLE_OVERLAYS,
        OVERLAYS_POPOVER,
    ];
    let rects: Vec<_> = order
        .iter()
        .map(|control_id| rect_of(control_id).ok_or(format!("missing {control_id}")))
        .collect::<Result<_, _>>()?;
    let lefts: Vec<f32> = rects.iter().map(|rect| rect.x).collect();

    for (pair, names) in lefts.windows(2).zip(order.windows(2)) {
        assert!(pair[0] < pair[1], "{} is not left of {}", names[0], names[1]);
    }

    let trailing_group_end = rects[22].max_x() + SPACER_PAD_POINTS;

    assert!(
        (trailing_group_end - REGION_VIEW.width_points).abs() <= 1.0,
        "the trailing group ends at {trailing_group_end}, not hard right at {}",
        REGION_VIEW.width_points
    );

    let mut lighter = region_with(TimelineSnapshot { shows_markers: false, ..keyed_snapshot() }, &mut atlas);
    let lighter_laid = lighter.laid_out(&REGION_VIEW, &mut atlas);
    let lighter_rects: Vec<_> = order[4..]
        .iter()
        .map(|control_id| {
            lighter_laid
                .hits
                .targets
                .iter()
                .find(|target| target.control_id == *control_id)
                .map(|target| target.rect)
                .ok_or(format!("missing {control_id}"))
        })
        .collect::<Result<Vec<_>, _>>()?;

    assert_eq!(lighter_rects.as_slice(), &rects[4..], "dropping the Marker menu moved the middle and trailing groups");

    Ok(())
}

#[test]
fn header_menus_time_jumps_and_snapping_run_their_operators() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);

    for (control_id, operation) in [
        (EDITOR_TYPE_MENU, PressedOperation::EditorTypeMenu),
        (VIEW_MENU, PressedOperation::Menu { menu: "TIME_MT_view".to_owned() }),
        (MARKER_MENU, PressedOperation::Menu { menu: "DOPESHEET_MT_marker".to_owned() }),
        (TIME_JUMP_BACKWARD, PressedOperation::Timeline(TimelineOperation::TimeJumpBackward)),
        (TIME_JUMP_FORWARD, PressedOperation::Timeline(TimelineOperation::TimeJumpForward)),
        (TOGGLE_SNAP_PLAYHEAD, PressedOperation::Timeline(TimelineOperation::ToggleSnapPlayhead)),
    ] {
        let at = centre_of(&mut region, &mut atlas, control_id).ok_or("control not laid out")?;
        let commands = click(&mut region, &mut atlas, at);

        assert_eq!(commands, vec![RegionCommand::RunOperator { operation }]);
    }

    assert_eq!(VIEW_MENU, "menu.TIME_MT_view");
    assert_eq!(MARKER_MENU, "menu.DOPESHEET_MT_marker");

    Ok(())
}

#[test]
fn snap_playhead_shows_the_scene_setting() -> TestOutcome {
    let mut atlas = load_system_atlas()?;

    for snapping in [false, true] {
        let mut region = region_with(TimelineSnapshot { snap_playhead: snapping, ..keyed_snapshot() }, &mut atlas);
        let icons = icons_in(&mut region, &mut atlas);
        let shown = if snapping { SNAP_PLAYHEAD_ON_ICON } else { SNAP_PLAYHEAD_OFF_ICON };
        let hidden = if snapping { SNAP_PLAYHEAD_OFF_ICON } else { SNAP_PLAYHEAD_ON_ICON };

        assert!(icons.iter().any(|icon| icon == shown), "{shown} missing");
        assert!(!icons.iter().any(|icon| icon == hidden), "{hidden} drawn");
    }

    Ok(())
}

#[test]
fn play_in_reverse_runs_the_reverse_operator_not_play() {
    assert_eq!(PLAY_REVERSE, "screen.animation_play.reverse");
    assert!(!PLAY_REVERSE.contains(':'));
}

#[test]
fn the_overlay_controls_toggle_overlays_and_open_the_dope_sheet_popover() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let toggle = centre_of(&mut region, &mut atlas, TOGGLE_OVERLAYS).ok_or("no overlay toggle")?;
    let opener = centre_of(&mut region, &mut atlas, OVERLAYS_POPOVER).ok_or("no overlay popover")?;
    let toggled = click(&mut region, &mut atlas, toggle);
    let opened = click(&mut region, &mut atlas, opener);

    assert!(toggled.contains(&RegionCommand::RunOperator {
        operation: PressedOperation::Timeline(TimelineOperation::ToggleOverlays)
    }));
    assert!(opened.iter().any(|command| matches!(
        command,
        RegionCommand::OpenHostedPopover {
            popover: HostedPopoverOpening::Animation { popover: AnimationPopover::DopeSheetOverlays, .. },
            ..
        }
    )));

    Ok(())
}

fn scene_strip_shades(snapshot: TimelineSnapshot, atlas: &mut GlyphAtlas) -> Vec<PointRect> {
    let shade = outside_scene_strip_colour();
    let mut region = region_with(snapshot, atlas);

    region
        .laid_out(&REGION_VIEW, atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::RoundBox(shaded) if shaded.fill_top == shade => Some(shaded.rect),
            _ => None,
        })
        .collect()
}

#[test]
fn frames_outside_the_followed_scene_strip_are_shaded_while_the_overlay_is_on() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let followed = TimelineSnapshot { scene_strip_range: Some([20.0, 60.0]), ..keyed_snapshot() };
    let shades = scene_strip_shades(followed.clone(), &mut atlas);
    let hidden = TimelineSnapshot { shows_scene_strip_range: false, ..followed.clone() };
    let without_overlays = TimelineSnapshot { shows_overlays: false, ..followed };

    assert_eq!(shades.len(), 2, "{shades:?}");
    assert!(shades[0].max_x() < shades[1].x, "the strip's own frames stay clear");
    assert!(scene_strip_shades(hidden, &mut atlas).is_empty());
    assert!(scene_strip_shades(without_overlays, &mut atlas).is_empty());
    assert!(scene_strip_shades(keyed_snapshot(), &mut atlas).is_empty(), "no strip is followed");

    Ok(())
}

#[test]
fn the_playback_and_settings_popovers_are_enabled_and_open_their_panels() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);

    for control_id in [PLAYBACK_POPOVER, AUTO_KEYING_POPOVER, TIME_JUMP_POPOVER, PLAYHEAD_SNAPPING_POPOVER] {
        let at = centre_of(&mut region, &mut atlas, control_id).ok_or(format!("missing {control_id}"))?;
        let commands = click(&mut region, &mut atlas, at);
        let panel = control_id.strip_prefix("popup.").ok_or("not a popover id")?;
        let opened = commands
            .iter()
            .any(|command| matches!(command, RegionCommand::OpenPopup { popup, .. } if popup.id() == panel));

        assert!(opened, "{control_id} answered {commands:?}");
    }

    let icons = icons_in(&mut region, &mut atlas);

    assert!(icons.iter().any(|icon| icon == "RECORD_OFF"), "{icons:?}");
    assert!(icons.iter().any(|icon| icon == SNAP_PLAYHEAD_OFF_ICON && icon == "PLAYHEAD_SNAP_OFF"), "{icons:?}");

    Ok(())
}

#[test]
fn playing_shows_one_wide_pause_button() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(TimelineSnapshot { playing: true, ..keyed_snapshot() }, &mut atlas);
    let icons = icons_in(&mut region, &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let play = laid.hits.targets.iter().find(|target| target.control_id == PLAY).ok_or("no play button")?;

    assert!(icons.iter().any(|icon| icon == PAUSE_ICON));
    assert!(!icons.iter().any(|icon| icon == PLAY_ICON));
    assert!(!laid.hits.targets.iter().any(|target| target.control_id == PLAY_REVERSE));
    assert_eq!(play.rect.width, 40.0);

    Ok(())
}

#[test]
fn every_drawn_icon_is_a_listed_melyth_icon() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);

    for icon in icons_in(&mut region, &mut atlas) {
        assert!(TIMELINE_ICONS.contains(&icon.as_str()), "{icon} is not listed");
    }

    Ok(())
}

#[test]
fn keys_of_selected_objects_are_marked_with_diamonds_on_their_frames() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let selected_x = x_of_frame(&region, 40.0);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let diamonds: Vec<(&str, f32)> = laid
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Icon(mark) if mark.icon == KEY_ICON || mark.icon == SELECTED_KEY_ICON => {
                Some((mark.icon.as_str(), mark.rect.x + 0.5 * mark.rect.width))
            }
            _ => None,
        })
        .collect();

    assert_eq!(diamonds.len(), 3);
    assert!(diamonds.iter().any(|(icon, x)| *icon == SELECTED_KEY_ICON && (x - selected_x).abs() <= 1.0));

    Ok(())
}

#[test]
fn playhead_shows_the_current_frame_number() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(TimelineSnapshot { current_frame: 87.0, ..keyed_snapshot() }, &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let frame_labels =
        laid.draw.items.iter().filter(|draw_item| matches!(draw_item, DrawItem::Text(run) if run.text == "87")).count();

    assert!(frame_labels >= 2);

    Ok(())
}

#[test]
fn dragging_in_the_ruler_scrubs_the_frame_as_one_gesture() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let first_x = x_of_frame(&region, 60.0);
    let second_x = x_of_frame(&region, 90.0);

    let pressed = frame_commands(&region.respond(&press(point(first_x, RULER_Y))));

    region.laid_out(&REGION_VIEW, &mut atlas);

    let still = frame_commands(&region.respond(&moved(point(first_x + 0.2, RULER_Y))));
    let dragged = frame_commands(&region.respond(&moved(point(second_x, RULER_Y + 50.0))));

    region.respond(&release(point(second_x, RULER_Y)));

    let after_release = frame_commands(&region.respond(&moved(point(first_x, RULER_Y))));

    assert_eq!(pressed.len(), 1);
    assert_eq!(pressed[0].0, 60);
    assert!(still.is_empty());
    assert_eq!(dragged.len(), 1);
    assert_eq!(dragged[0].0, 90);
    assert_eq!(dragged[0].1, pressed[0].1);
    assert!(pressed[0].1.is_some());
    assert!(after_release.is_empty());

    Ok(())
}

#[test]
fn a_late_snapshot_does_not_pull_the_playhead_back_while_scrubbing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let x = x_of_frame(&region, 100.0);

    region.respond(&press(point(x, RULER_Y)));
    region.adopt(keyed_snapshot());

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);

    assert!(laid.draw.items.iter().any(|item| matches!(item, DrawItem::Text(run) if run.text == "100")));

    Ok(())
}

#[test]
fn dragging_the_end_field_sets_the_end_frame() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let at = centre_of(&mut region, &mut atlas, "scene.frame_end").ok_or("no end field")?;

    region.respond(&press(at));
    region.laid_out(&REGION_VIEW, &mut atlas);
    region.respond(&moved(point(at.x + 5.0, at.y)));

    let reply = region.respond(&moved(point(at.x + 15.0, at.y)));

    region.respond(&release(point(at.x + 15.0, at.y)));

    let ends: Vec<i64> = reply
        .commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::SetProperty { field: path, value: ShownValue::Whole(frame), gesture: Some(_) }
                if path == "scene.frame_end" =>
            {
                Some(*frame)
            }
            _ => None,
        })
        .collect();

    assert_eq!(ends, vec![260]);

    Ok(())
}

#[test]
fn preview_range_switches_the_range_fields_to_the_preview_paths() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let toggle = centre_of(&mut region, &mut atlas, USE_PREVIEW_RANGE_PATH).ok_or("no preview toggle")?;
    let commands = click(&mut region, &mut atlas, toggle);

    region.adopt(TimelineSnapshot { use_preview_range: true, ..keyed_snapshot() });

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let paths: Vec<&str> = laid
        .hits
        .targets
        .iter()
        .filter_map(|target| match &target.action {
            HitAction::SetProperty { field: path, .. } => Some(path.path()),
            _ => None,
        })
        .collect();

    assert_eq!(
        commands,
        vec![RegionCommand::SetProperty {
            field: USE_PREVIEW_RANGE_PATH.to_owned().into(),
            value: ShownValue::Flag(true),
            gesture: None
        }]
    );
    assert!(paths.contains(&"scene.frame_preview_start"));
    assert!(paths.contains(&"scene.frame_preview_end"));

    Ok(())
}

#[test]
fn scrolling_zooms_around_the_pointer_and_pans_sideways() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let before = region.view_range();
    let anchor_x = x_of_frame(&region, 120.0);

    let zoomed = region.respond(&RegionEvent::Scrolled {
        point: point(anchor_x, 100.0),
        delta_x_points: 0.0,
        delta_y_points: 40.0,
    });
    let after_zoom = region.view_range();

    region.respond(&RegionEvent::Scrolled { point: point(anchor_x, 100.0), delta_x_points: 50.0, delta_y_points: 0.0 });

    let after_pan = region.view_range();
    let ignored = region.respond(&RegionEvent::Scrolled {
        point: point(anchor_x, 10.0),
        delta_x_points: 0.0,
        delta_y_points: 40.0,
    });

    assert!(zoomed.redraw);
    assert!(after_zoom.last - after_zoom.first < before.last - before.first);
    assert!((x_of_frame(&region, 120.0) - anchor_x).abs() > 1.0);
    assert!(after_pan.first < after_zoom.first);
    assert!(!ignored.redraw);
    assert_eq!(region.view_range(), after_pan);

    Ok(())
}

#[test]
fn an_unchanged_snapshot_keeps_the_painted_layout() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);

    region.note_painted();
    region.adopt(keyed_snapshot());

    let kept = !region.needs_paint();

    region.adopt(TimelineSnapshot { current_frame: 2.0, ..keyed_snapshot() });

    assert!(kept);
    assert!(region.needs_paint());

    Ok(())
}

#[test]
fn ruler_steps_follow_the_frame_rate_like_the_reference() {
    assert_eq!(major_step_frames(24, 1.0, 45.0), 48);
    assert_eq!(major_step_frames(24, 5.0, 45.0), 12);
    assert_eq!(major_step_frames(24, 30.0, 45.0), 2);
    assert_eq!(minor_step_frames(12), Some(6));
    assert_eq!(minor_step_frames(1), None);
}

fn median_of(mut samples: Vec<Duration>) -> Duration {
    samples.sort();

    samples[samples.len() / 2]
}

#[test]
fn layout_and_scrub_stay_inside_their_time_budgets() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let mut layouts = Vec::new();
    let mut scrubs = Vec::new();

    region.respond(&press(point(10.0, RULER_Y)));
    for step in 0..200 {
        let x = 20.0 + (step % 100) as f32 * 9.0;

        let scrub_started = Instant::now();

        region.respond(&moved(point(x, RULER_Y)));
        scrubs.push(scrub_started.elapsed());

        let layout_started = Instant::now();

        region.laid_out(&REGION_VIEW, &mut atlas);
        layouts.push(layout_started.elapsed());
    }

    region.respond(&release(point(10.0, RULER_Y)));

    let layout = median_of(layouts);
    let scrub = median_of(scrubs);

    assert!(layout < Duration::from_micros(200), "layout took {layout:?}");
    assert!(scrub < Duration::from_micros(100), "scrub took {scrub:?}");

    Ok(())
}

fn control_ids_in(region: &mut TimelineRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.hits.targets.iter().map(|target| target.control_id.clone()).collect()
}

#[test]
fn the_marker_menu_is_in_the_header_only_while_markers_are_shown() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut showing = region_with(TimelineSnapshot { shows_markers: true, ..keyed_snapshot() }, &mut atlas);
    let mut hiding = region_with(TimelineSnapshot { shows_markers: false, ..keyed_snapshot() }, &mut atlas);

    let shown = control_ids_in(&mut showing, &mut atlas);
    let hidden = control_ids_in(&mut hiding, &mut atlas);

    assert!(shown.iter().any(|control_id| control_id == MARKER_MENU), "controls {shown:?}");
    assert!(hidden.iter().all(|control_id| control_id != MARKER_MENU), "controls {hidden:?}");
    assert!(hidden.iter().any(|control_id| control_id == VIEW_MENU), "controls {hidden:?}");

    Ok(())
}

#[test]
fn the_current_frame_field_takes_subframes_when_the_scene_shows_them() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region =
        region_with(TimelineSnapshot { current_frame: 12.5, shows_subframe: true, ..keyed_snapshot() }, &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let field = laid
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "scene.frame_float")
        .ok_or("the subframe field is not laid out")?;

    assert!(
        matches!(&field.action, HitAction::SetProperty { current: ShownValue::Real(frame), .. } if *frame == 12.5),
        "action {:?}",
        field.action
    );
    assert!(laid.hits.targets.iter().all(|target| target.control_id != FRAME_CURRENT_PATH));
    assert!(
        laid.draw.items.iter().any(|item| matches!(item, DrawItem::Text(run) if run.text == "12.50")),
        "the field does not show the subframe"
    );

    Ok(())
}

fn header_rects(region: &mut TimelineRegion, atlas: &mut GlyphAtlas) -> Vec<(String, [f32; 4])> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.hits
        .targets
        .iter()
        .filter(|target| target.rect.max_y() <= 26.0)
        .map(|target| {
            (target.control_id.clone(), [target.rect.x, target.rect.y, target.rect.width, target.rect.height])
        })
        .collect()
}

fn tooltip_of(region: &mut TimelineRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<String> {
    let laid = region.laid_out(&REGION_VIEW, atlas);
    let target = laid.hits.targets.iter().find(|target| target.control_id == control_id)?;

    target.tooltip.clone()
}

#[test]
fn every_wired_header_control_keeps_its_tooltip() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);

    for (control_id, tooltip) in [
        (EDITOR_TYPE_MENU, "Editor Type: current editor type for this area"),
        (VIEW_MENU, "View"),
        (MARKER_MENU, "Marker"),
        (TOGGLE_AUTO_KEYING, "Auto Keying"),
        (JUMP_TO_START, "Jump to Endpoint"),
        (JUMP_TO_PREVIOUS_KEY, "Jump to Keyframe"),
        (PLAY_REVERSE, "Play Animation in Reverse"),
        (PLAY, "Play Animation"),
        (JUMP_TO_NEXT_KEY, "Jump to Keyframe"),
        (JUMP_TO_END, "Jump to Endpoint"),
        (TIME_JUMP_BACKWARD, "Jump Time Backward"),
        (TIME_JUMP_FORWARD, "Jump Time Forward"),
        (TOGGLE_SNAP_PLAYHEAD, "Snap Playhead"),
        (FRAME_CURRENT_PATH, "Current Frame"),
        (USE_PREVIEW_RANGE_PATH, "Use Preview Range"),
        ("scene.frame_start", "Start Frame"),
        ("scene.frame_end", "End Frame"),
    ] {
        let shown = tooltip_of(&mut region, &mut atlas, control_id).ok_or(format!("missing {control_id}"))?;

        assert_eq!(shown, tooltip, "{control_id}");
    }

    Ok(())
}

#[test]
fn hovering_a_transport_button_moves_no_header_control() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let before = header_rects(&mut region, &mut atlas);
    let at = centre_of(&mut region, &mut atlas, PLAY).ok_or("no play button")?;

    region.respond(&moved(at));

    let after = header_rects(&mut region, &mut atlas);

    assert_eq!(before, after);

    Ok(())
}

#[test]
fn a_new_current_frame_moves_no_header_control() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let before = header_rects(&mut region, &mut atlas);

    region.adopt(TimelineSnapshot { current_frame: 97.0, ..keyed_snapshot() });

    let after = header_rects(&mut region, &mut atlas);

    assert_eq!(before, after);

    Ok(())
}

#[test]
fn the_header_and_the_playhead_take_the_reference_s_own_measures() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = keyed_snapshot();
    let start_path = snapshot.start_path();
    let end_path = snapshot.end_path();
    let mut region = region_with(snapshot, &mut atlas);
    let start_text = atlas.measure_width_points("Start", 11.0);
    let end_text = atlas.measure_width_points("End", 11.0);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let width_of_control = |control_id: &str| {
        laid.hits.targets.iter().find(|target| target.control_id == control_id).map(|target| target.rect.width)
    };
    let key_sides: Vec<f32> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) if mark.icon == KEY_ICON || mark.icon == SELECTED_KEY_ICON => Some(mark.rect.width),
            _ => None,
        })
        .collect();
    let playhead_box_heights: Vec<f32> = laid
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

    assert_eq!(width_of_control(EDITOR_TYPE_MENU), Some(32.0), "the editor-type button is 1.6 widget units");
    assert_eq!(width_of_control(TIME_JUMP_POPOVER), Some(20.0), "an icon-less popover arrow is one unit");
    assert_eq!(width_of_control(PLAYHEAD_SNAPPING_POPOVER), Some(20.0), "every popover arrow is one unit");
    assert_eq!(width_of_control(FRAME_CURRENT_PATH), Some(79.0), "the current-frame field is 0.95 + 3 units");
    assert_eq!(width_of_control(start_path), Some(start_text.trunc() + 84.0), "Start is its text at scale_x 0.8");
    assert_eq!(width_of_control(end_path), Some(end_text.trunc() + 84.0), "End is its text at scale_x 0.8");
    assert!(!key_sides.is_empty(), "the key row draws its diamonds");
    assert!(key_sides.iter().all(|side| *side == 10.0), "a key is half a widget unit a side: {key_sides:?}");
    assert!(
        playhead_box_heights.contains(&19.0),
        "the frame box leaves a two-point margin in the 23-point scrub strip: {playhead_box_heights:?}"
    );
    assert!(stalk_widths.contains(&3.0), "the playhead stalk fills three points: {stalk_widths:?}");
    assert!(stalk_widths.contains(&5.0), "the stalk's shadow adds a point each side: {stalk_widths:?}");

    Ok(())
}

const NARROW_HEADER_VIEW: RegionView = RegionView { width_points: 300.0, height_points: 160.0, scroll_y_points: 0.0 };

fn scrolled_sideways(
    region: &mut TimelineRegion,
    atlas: &mut GlyphAtlas,
    view: &RegionView,
    at: RegionPoint,
    delta_x_points: f32,
) -> bool {
    let reply = region.respond(&RegionEvent::Scrolled { point: at, delta_x_points, delta_y_points: 0.0 });

    region.laid_out(view, atlas);

    reply.redraw
}

fn header_x_of(
    region: &mut TimelineRegion,
    atlas: &mut GlyphAtlas,
    view: &RegionView,
    control_id: &str,
) -> Option<f32> {
    let laid = region.laid_out(view, atlas);

    laid.hits
        .targets
        .iter()
        .find(|target| target.control_id == control_id && target.rect.max_y() <= 26.0)
        .map(|target| target.rect.x)
}

#[test]
fn scrolling_over_a_clipped_timeline_header_moves_it_and_stops_at_both_ends() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TimelineRegion::new();

    region.adopt(keyed_snapshot());
    region.laid_out(&NARROW_HEADER_VIEW, &mut atlas);

    let narrow = NARROW_HEADER_VIEW;
    let over_header = point(150.0, 12.0);
    let start = header_x_of(&mut region, &mut atlas, &narrow, VIEW_MENU).ok_or("no View menu")?;

    assert!(
        !scrolled_sideways(&mut region, &mut atlas, &narrow, over_header, 40.0),
        "a header at its start scrolls no further back"
    );
    assert!(scrolled_sideways(&mut region, &mut atlas, &narrow, over_header, -40.0));
    assert_eq!(header_x_of(&mut region, &mut atlas, &narrow, VIEW_MENU), Some(start - 40.0));
    assert!(scrolled_sideways(&mut region, &mut atlas, &narrow, over_header, -10_000.0));
    assert!(
        !scrolled_sideways(&mut region, &mut atlas, &narrow, over_header, -40.0),
        "a header at its end scrolls no further on"
    );
    assert!(scrolled_sideways(&mut region, &mut atlas, &narrow, over_header, 10_000.0));
    assert_eq!(header_x_of(&mut region, &mut atlas, &narrow, VIEW_MENU), Some(start));

    Ok(())
}

#[test]
fn scrolling_over_the_frame_area_moves_no_timeline_header_control() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TimelineRegion::new();

    region.adopt(keyed_snapshot());
    region.laid_out(&NARROW_HEADER_VIEW, &mut atlas);

    let narrow = NARROW_HEADER_VIEW;
    let before = header_x_of(&mut region, &mut atlas, &narrow, VIEW_MENU).ok_or("no View menu")?;

    scrolled_sideways(&mut region, &mut atlas, &narrow, point(150.0, 90.0), -200.0);

    assert_eq!(header_x_of(&mut region, &mut atlas, &narrow, VIEW_MENU), Some(before));

    Ok(())
}

#[test]
fn a_timeline_header_that_fits_its_strip_never_scrolls() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(keyed_snapshot(), &mut atlas);
    let before = header_x_of(&mut region, &mut atlas, &REGION_VIEW, VIEW_MENU).ok_or("no View menu")?;

    assert!(!scrolled_sideways(&mut region, &mut atlas, &REGION_VIEW, point(150.0, 12.0), -40.0));
    assert_eq!(header_x_of(&mut region, &mut atlas, &REGION_VIEW, VIEW_MENU), Some(before));

    Ok(())
}

#[test]
fn a_region_shorter_than_the_animation_minimum_draws_the_playhead_box_without_stalk_or_tip() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let tip_lines = |view: &RegionView, atlas: &mut GlyphAtlas| {
        let mut region = TimelineRegion::new();

        region.adopt(keyed_snapshot());

        region
            .laid_out(view, atlas)
            .draw
            .items
            .iter()
            .filter(|drawn| {
                matches!(drawn, DrawItem::Line(line) if line.from.y == line.to.y && (line.to.x - line.from.x - 11.0).abs() < 0.001)
            })
            .count()
    };
    let startup = RegionView { width_points: 1048.0, height_points: 46.5, scroll_y_points: 0.0 };

    assert_eq!(tip_lines(&startup, &mut atlas), 0, "the startup timeline is shorter than 1.1 headers below its header");
    assert!(tip_lines(&REGION_VIEW, &mut atlas) > 0, "a taller timeline draws the tip");

    Ok(())
}

#[test]
fn each_timeline_popup_names_the_panel_its_control_opens() {
    for popup in
        [TimelinePopup::Playback, TimelinePopup::AutoKeying, TimelinePopup::TimeJump, TimelinePopup::PlayheadSnapping]
    {
        assert_eq!(popup.control_id(), format!("popup.{}", popup.panel_id()));
    }
}
