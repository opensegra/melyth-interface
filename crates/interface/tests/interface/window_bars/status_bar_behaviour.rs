use melyth_interface::hit_path::menu_choice::MenuChoice;
use std::time::{Duration, Instant};

use melyth_action_values::document::running_work_ids::{JobId, JobKind};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::window_bars::byte_unit_format::format_byte_unit;
use melyth_interface::window_bars::running_jobs_template::{
    CANCEL_TOOLTIP, SHOW_RENDER_ARRIVES, SHOW_RENDER_TITLE, STOPPING_TITLE, progress_tooltip, simple_timecode,
};
use melyth_interface::window_bars::status_bar_display::StatusBarDisplay;
use melyth_interface::window_bars::status_bar_layout::{BarGroupWidths, flexible_group_lefts};
use melyth_interface::window_bars::status_bar_region::StatusBarRegion;
use melyth_interface::window_bars::status_bar_snapshot::{
    ExtensionsUpdates, HintInput, RunningJob, SHOW_FOR_UPDATE_OPERATOR, SHOW_ONLINE_OPERATOR, StatusBarSnapshot,
    StatusHint,
};
use melyth_interface::window_bars::window_bar_icons::{
    CANCEL_JOB_ICON, COMMAND_KEY_ICON, MOUSE_LEFT_DRAG_ICON, MOUSE_LEFT_ICON, MOUSE_RIGHT_ICON, MOUSE_WHEEL_ICON,
    RENDER_JOB_ICON, SHIFT_KEY_ICON, STATUS_BAR_ICONS, WARNING_ICON,
};
use melyth_interface::window_bars::window_bar_operators::STATUS_BAR_CONTEXT_MENU;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const BAR_VIEW: RegionView = RegionView { width_points: 1400.0, height_points: 22.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn viewport_snapshot() -> StatusBarSnapshot {
    StatusBarSnapshot {
        hints: vec![
            StatusHint::from_pair("click:left", "Select"),
            StatusHint::from_pair("drag:left", "Box Select"),
            StatusHint::from_pair("⇧ MOUSE_RMB", "Place Cursor"),
            StatusHint::from_pair("wheel", "Zoom View"),
        ],
        hover_description: None,
        warning: None,
        job: None,
        statistics: Some("Scene Collection | Cube | Verts:8 | Faces:6 | Tris:12 | Objects:1/3".to_owned()),
        scene_duration: None,
        allocator_in_use_bytes: Some(259_883_008),
        version: Some("0.0.1".to_owned()),
        extensions_updates: None,
    }
}

fn region_with(snapshot: StatusBarSnapshot, atlas: &mut GlyphAtlas) -> StatusBarRegion {
    let mut region = StatusBarRegion::new();

    region.adopt(snapshot);
    region.laid_out(&BAR_VIEW, atlas);

    region
}

fn text_left_of(region: &mut StatusBarRegion, atlas: &mut GlyphAtlas, wanted: &str) -> Option<f32> {
    let laid = region.laid_out(&BAR_VIEW, atlas);

    laid.draw.items.iter().find_map(|drawn_item| match drawn_item {
        DrawItem::Text(run) if run.text == wanted => Some(run.baseline_origin.x),
        _ => None,
    })
}

fn drawn(region: &mut StatusBarRegion, atlas: &mut GlyphAtlas) -> (Vec<String>, Vec<String>) {
    let laid = region.laid_out(&BAR_VIEW, atlas);
    let mut texts = Vec::new();
    let mut icons = Vec::new();

    for drawn_item in &laid.draw.items {
        match drawn_item {
            DrawItem::Text(run) => texts.push(run.text.clone()),
            DrawItem::Icon(mark) => icons.push(mark.icon.clone()),
            _ => {}
        }
    }

    (texts, icons)
}

fn press(at: RegionPoint, button: LogicalPointerButton) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button, modifiers: KeyModifiers::default(), clicks: 1 }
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

#[test]
fn hint_tokens_become_blender_icons_or_keys() {
    let hint = StatusHint::from_pair("⌘ ⇧ click:left Tab", "Extend");

    assert_eq!(
        hint.inputs,
        vec![
            HintInput::Icon(COMMAND_KEY_ICON.to_owned()),
            HintInput::Icon(SHIFT_KEY_ICON.to_owned()),
            HintInput::Icon(MOUSE_LEFT_ICON.to_owned()),
            HintInput::Key("Tab".to_owned()),
        ]
    );
}

#[test]
fn info_joins_statistics_memory_and_version() {
    assert_eq!(
        viewport_snapshot().info_text(),
        "Scene Collection | Cube | Verts:8 | Faces:6 | Tris:12 | Objects:1/3 | Memory: 247.8 MiB | 0.0.1",
        "259883008 allocator bytes read 247.8 MiB, the way the reference prints MEM_get_memory_in_use() through \
         BLI_str_format_byte_unit at info_stats.cc:797-799 (D-7341)"
    );
}

const MEASURED_BYTE_SIZES: [u64; 8] =
    [0, 1023, 1024, 1500, 259_883_008, 1_073_741_824, 2_000_000_000, 1_099_511_627_776];

#[test]
fn memory_is_formatted_in_binary_byte_units_as_the_reference_does() {
    let shown: Vec<String> = MEASURED_BYTE_SIZES.iter().map(|bytes| format_byte_unit(*bytes)).collect();

    assert_eq!(
        shown,
        ["0 B", "1023 B", "1 KiB", "1 KiB", "247.8 MiB", "1.0 GiB", "1.86 GiB", "1.0 TiB"],
        "BLI_str_format_byte_unit with base_10 false divides by 1024 into B, KiB, MiB, GiB, TiB, PiB, prints \
         max(order - 1, 0) decimals and strips trailing zeros down to the first decimal place \
         (blender/source/blender/blenlib/intern/string.cc:1209-1237 and :994-1012); Melyth used to print \
         {{megabytes:.1}} MiB at every size, so 1073741824 bytes read \"1024.0 MiB\" (D-7342)"
    );
}

#[test]
fn bar_draws_hints_left_and_statistics_right() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(viewport_snapshot(), &mut atlas);

    let (texts, icons) = drawn(&mut region, &mut atlas);
    let info = region.info_text().to_owned();

    assert_eq!(texts, vec!["Select", "Box Select", "Place Cursor", "Zoom View", info.as_str()]);
    assert_eq!(icons, vec![MOUSE_LEFT_ICON, MOUSE_LEFT_DRAG_ICON, SHIFT_KEY_ICON, MOUSE_RIGHT_ICON, MOUSE_WHEEL_ICON]);
    assert_eq!(region.preferred_size_points(), 22.0);
    for icon in icons {
        assert!(STATUS_BAR_ICONS.contains(&icon.as_str()), "{icon} is not listed");
    }

    Ok(())
}

#[test]
fn warning_comes_before_the_hints() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot =
        StatusBarSnapshot { warning: Some("Active object has negative scale".to_owned()), ..viewport_snapshot() };
    let mut region = region_with(snapshot, &mut atlas);

    let (texts, icons) = drawn(&mut region, &mut atlas);

    let info_text = region.info_text().to_owned();
    let warning_x =
        text_left_of(&mut region, &mut atlas, "Active object has negative scale").ok_or("the warning was not drawn")?;
    let first_hint_x = text_left_of(&mut region, &mut atlas, "Select").ok_or("the hints were not drawn")?;
    let info_x = text_left_of(&mut region, &mut atlas, &info_text).ok_or("the info was not drawn")?;

    assert!(texts.contains(&"Active object has negative scale".to_owned()));
    assert_eq!(icons.last().map(String::as_str), Some(WARNING_ICON));
    assert!(
        first_hint_x < warning_x && warning_x < info_x,
        "the reference draws the input status, then the reports banner, then the info (space_statusbar.py), got hints at {first_hint_x}, the warning at {warning_x} and the info at {info_x}"
    );

    Ok(())
}

#[test]
fn a_hovered_control_description_takes_the_hints_place() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot =
        StatusBarSnapshot { hover_description: Some("Play Animation · ⇧Space".to_owned()), ..viewport_snapshot() };
    let mut region = region_with(snapshot, &mut atlas);

    let (texts, _) = drawn(&mut region, &mut atlas);

    assert!(texts.iter().any(|text| text == "Play Animation · ⇧Space"));
    assert!(!texts.iter().any(|text| text == "Box Select"));
    assert!(region.laid_out(&BAR_VIEW, &mut atlas).hits.targets.is_empty());

    Ok(())
}

#[test]
fn running_job_shows_progress_and_cancels_on_click() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let job = RunningJob {
        id: 7,
        title: "Render".to_owned(),
        done: 3,
        total: 10,
        others_running: 1,
        kind: JobKind::Other,
        stopping: false,
        shows_render_view: false,
        started: Instant::now(),
    };
    let mut region = region_with(StatusBarSnapshot { job: Some(job), ..viewport_snapshot() }, &mut atlas);

    let (texts, icons) = drawn(&mut region, &mut atlas);
    let laid = region.laid_out(&BAR_VIEW, &mut atlas);
    let cancel = laid.hits.targets.iter().find(|target| target.control_id == "job.cancel:7").ok_or("no cancel")?;
    let centre =
        RegionPoint { x: cancel.rect.x + 0.5 * cancel.rect.width, y: cancel.rect.y + 0.5 * cancel.rect.height };
    let pressed = region.respond(&press(centre, LogicalPointerButton::Primary));

    region.laid_out(&BAR_VIEW, &mut atlas);

    let released = region.respond(&release(centre));

    assert!(texts.contains(&"Render".to_owned()));
    assert!(texts.contains(&"+1".to_owned()));
    assert!(icons.contains(&CANCEL_JOB_ICON.to_owned()));
    assert!(pressed.commands.is_empty());
    assert_eq!(
        released.commands,
        vec![RegionCommand::RunOperator { operation: PressedOperation::CancelJob { job: JobId(7) } }]
    );

    Ok(())
}

#[test]
fn the_job_tooltip_gives_the_time_remaining_and_elapsed_as_simple_timecodes() {
    assert_eq!(simple_timecode(0.0), "00:00.00");
    assert_eq!(simple_timecode(75.5), "01:15.50");
    assert_eq!(simple_timecode(3725.25), "01:02:05.25");
    assert_eq!(progress_tooltip(0.0, 10.0), "Time Remaining: Unknown\nTime Elapsed: 00:10.00");
    assert_eq!(progress_tooltip(0.25, 10.0), "Time Remaining: 00:30.00\nTime Elapsed: 00:10.00");
}

#[test]
fn a_render_job_shows_its_render_button_disabled_and_a_stopping_job_says_canceling() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let render = RunningJob {
        id: 9,
        title: "Render".to_owned(),
        done: 1,
        total: 4,
        others_running: 0,
        kind: JobKind::Render,
        stopping: false,
        shows_render_view: true,
        started: Instant::now() - Duration::from_secs(10),
    };
    let stopping = RunningJob { stopping: true, ..render.clone() };
    let mut region = region_with(StatusBarSnapshot { job: Some(render), ..viewport_snapshot() }, &mut atlas);

    let (texts, icons) = drawn(&mut region, &mut atlas);
    let arriving =
        PressedOperation::Arriving { issue: SHOW_RENDER_ARRIVES.to_owned(), label: SHOW_RENDER_TITLE.to_owned() }
            .control_id();
    let laid = region.laid_out(&BAR_VIEW, &mut atlas);
    let show_render = laid.hits.targets.iter().find(|target| target.control_id == arriving).ok_or("show render")?;
    let shown_disabled = !show_render.enabled;
    let centre = RegionPoint {
        x: show_render.rect.x + 0.5 * show_render.rect.width,
        y: show_render.rect.y + 0.5 * show_render.rect.height,
    };
    let mut commands = region.respond(&press(centre, LogicalPointerButton::Primary)).commands;

    region.laid_out(&BAR_VIEW, &mut atlas);
    commands.extend(region.respond(&release(centre)).commands);

    let mut stopping_region = region_with(StatusBarSnapshot { job: Some(stopping), ..viewport_snapshot() }, &mut atlas);
    let (stopping_texts, _) = drawn(&mut stopping_region, &mut atlas);

    assert!(icons.contains(&RENDER_JOB_ICON.to_owned()), "a render job leads with the scene icon");
    assert!(texts.contains(&"Render".to_owned()));
    assert_eq!(SHOW_RENDER_ARRIVES, "#2759");
    assert!(shown_disabled, "the show-render button is shown disabled until #2759");
    assert!(
        !commands.iter().any(|command| matches!(command, RegionCommand::RunOperator { .. })),
        "the disabled button presses nothing: {commands:?}"
    );
    assert!(stopping_texts.contains(&STOPPING_TITLE.to_owned()));
    assert!(!stopping_texts.contains(&"Render".to_owned()), "a stopping job's title gives way to Canceling...");
    assert_eq!(CANCEL_TOOLTIP, "Stop this job");

    Ok(())
}

#[test]
fn right_click_opens_the_status_bar_menu() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(viewport_snapshot(), &mut atlas);

    let reply = region.respond(&press(RegionPoint { x: 600.0, y: 11.0 }, LogicalPointerButton::Secondary));

    let [RegionCommand::OpenOperationMenu { control_id, choices, .. }] = reply.commands.as_slice() else {
        return Err("expected one menu".into());
    };

    let options: Vec<_> = choices.iter().map(|choice| &choice.option).collect();

    assert_eq!(control_id, STATUS_BAR_CONTEXT_MENU);

    let labels: Vec<&str> = options.iter().map(|option| option.label.as_str()).collect();

    assert_eq!(
        labels,
        ["Scene Statistics", "Scene Duration", "System Memory", "Video Memory", "Extensions Updates", "Melyth Version"],
        "ed_screens_statusbar_menu_create lists the duration second (screen_ops.cc:6158-6170)"
    );
    assert!(options[0].arrives.is_none() && options[1].arrives.is_none(), "the four the bar serves are live");
    assert!(options[3].arrives.is_some(), "video memory is greyed with its reason");
    assert!(
        options[4].arrives.is_none(),
        "space_userpref.py:347-361 draws Extensions Updates as a live row, and the bar serves it (D-7919)"
    );

    Ok(())
}

#[test]
fn choosing_a_display_row_turns_that_field_off_and_on() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(viewport_snapshot(), &mut atlas);

    region.respond(&press(RegionPoint { x: 600.0, y: 11.0 }, LogicalPointerButton::Secondary));

    let chosen = region.respond(&RegionEvent::MenuChosen {
        control_id: STATUS_BAR_CONTEXT_MENU.to_owned(),
        choice: MenuChoice::Region(PressedOperation::StatusBarDisplay(StatusBarDisplay::SceneStatistics)),
    });

    assert_eq!(
        chosen.commands.as_slice(),
        [RegionCommand::SetProperty {
            field: "interface.scene_statistics".into(),
            value: ShownValue::Flag(false),
            gesture: None,
        }],
        "the statistics are drawn, so the row turns them off"
    );

    let duration = region.respond(&RegionEvent::MenuChosen {
        control_id: STATUS_BAR_CONTEXT_MENU.to_owned(),
        choice: MenuChoice::Region(PressedOperation::StatusBarDisplay(StatusBarDisplay::SceneDuration)),
    });

    assert_eq!(
        duration.commands.as_slice(),
        [RegionCommand::SetProperty {
            field: "interface.scene_duration".into(),
            value: ShownValue::Flag(true),
            gesture: None,
        }],
        "the duration is not drawn, so the row turns it on"
    );

    let unknown = region.respond(&RegionEvent::MenuChosen {
        control_id: STATUS_BAR_CONTEXT_MENU.to_owned(),
        choice: MenuChoice::Region(PressedOperation::StatusBarDisplay(StatusBarDisplay::VideoMemory)),
    });

    assert!(unknown.commands.is_empty(), "a row shown disabled with its reason sets nothing");

    Ok(())
}

#[test]
fn hover_over_plain_text_changes_nothing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(viewport_snapshot(), &mut atlas);

    region.note_painted();

    let items_before = region.laid_out(&BAR_VIEW, &mut atlas).draw.items.as_ptr();

    let first = region.respond(&moved(RegionPoint { x: 40.0, y: 11.0 }));
    let second = region.respond(&moved(RegionPoint { x: 41.0, y: 11.0 }));
    let items_after = region.laid_out(&BAR_VIEW, &mut atlas).draw.items.as_ptr();

    assert!(!first.redraw && !second.redraw);
    assert!(!region.needs_paint());
    assert_eq!(items_before, items_after);

    Ok(())
}

#[test]
fn status_bar_layout_stays_under_a_tenth_of_a_millisecond() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(viewport_snapshot(), &mut atlas);
    let mut timings = Vec::new();

    for index in 0..41 {
        let snapshot = StatusBarSnapshot {
            statistics: Some(format!("Scene Collection | Verts:{index} | Faces:6 | Tris:12 | Objects:1/3")),
            ..viewport_snapshot()
        };

        region.adopt(snapshot);

        let started = Instant::now();

        region.laid_out(&BAR_VIEW, &mut atlas);
        timings.push(started.elapsed());
    }

    timings.sort();

    let median = timings[timings.len() / 2];

    assert!(median < Duration::from_micros(100), "layout took {median:?}");

    Ok(())
}

#[test]
fn the_job_progress_bar_is_a_full_unit_tall_and_names_its_percentage() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = viewport_snapshot();

    snapshot.job = Some(RunningJob {
        id: 7,
        title: "Render".to_owned(),
        done: 3,
        total: 4,
        others_running: 0,
        kind: JobKind::Other,
        stopping: false,
        shows_render_view: false,
        started: Instant::now(),
    });

    let mut region = region_with(snapshot, &mut atlas);
    let laid = region.laid_out(&BAR_VIEW, &mut atlas);
    let boxes: Vec<PointRect> = laid
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::RoundBox(round) => Some(round.rect),
            _ => None,
        })
        .collect();
    let texts: Vec<String> = laid
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect();

    assert!(
        boxes.iter().any(|rect| rect.width == 120.0 && rect.height == 20.0),
        "UI_UNIT_X * 6 by UI_UNIT_Y, not 120 by 10: {boxes:?}"
    );
    assert!(boxes.iter().any(|rect| rect.width == 90.0 && rect.height == 20.0), "the bar is clipped to the fraction");
    assert!(texts.contains(&"75%".to_owned()), "the reference draws the percentage inside the bar: {texts:?}");

    Ok(())
}

#[test]
fn the_running_job_sits_on_the_bars_own_middle_and_the_info_ends_flush_right() {
    let widths = BarGroupWidths { hints: 300.0, middle: 200.0, info: 400.0 };
    let lefts = flexible_group_lefts(1400.0, &widths);

    assert!(
        (lefts.middle - 589.0).abs() < 1.0,
        "two flexible spacers carry the middle group to the bar's own middle: left {}",
        lefts.middle
    );
    assert!(
        (lefts.info + 400.0 - 1392.0).abs() < 1.0,
        "the status info group ends flush right, with no 0.6 width cap: left {}",
        lefts.info
    );

    let tight = flexible_group_lefts(300.0, &widths);

    assert!(tight.middle < lefts.middle, "with no room to give, nothing stretches");
}

#[test]
fn the_hints_start_at_the_global_side_padding_with_the_reference_labels_and_separators() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(viewport_snapshot(), &mut atlas);
    let icons: Vec<PointRect> = region
        .laid_out(&BAR_VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Icon(mark) => Some(mark.rect),
            _ => None,
        })
        .collect();
    let first = icons.first().ok_or("no hint icon drawn")?;

    assert_eq!(
        first.x, 6.0,
        "the region starts 4.0f * UI_SCALE_FAC in, and the 16 pt icon is centred in its one-unit icon-only label"
    );

    let second = icons.get(1).ok_or("no second hint icon")?;
    let pixels_per_point = 2.0_f32;
    let label_pixels = (atlas.measure_width_points("Select", 11.0) * pixels_per_point).trunc();
    let pulled_pixels = (6.0 * pixels_per_point * -0.9_f32).trunc();
    let spaced_pixels = (6.0 * pixels_per_point * 0.6_f32).trunc();
    let label_pad_pixels = (20.0 * pixels_per_point * 0.25_f32).ceil();
    let second_slot = 4.0 + 20.0 + (pulled_pixels + label_pixels + label_pad_pixels + spaced_pixels) / pixels_per_point;

    assert_eq!(
        second.x,
        second_slot + 2.0,
        "icon label, separator(-0.9), text label (text_pad_none) and separator(0.6), each separator \
         int(6 * UI_SCALE_FAC * factor) pixels (interface_template_status.cc:358-374, interface_layout.cc:3452-3453)"
    );

    Ok(())
}

#[test]
fn the_extensions_updates_indicator_counts_the_updates_and_opens_the_section() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = StatusBarSnapshot {
        extensions_updates: Some(ExtensionsUpdates::Available { count: 3 }),
        ..viewport_snapshot()
    };
    let mut region = region_with(snapshot, &mut atlas);

    let (texts, icons) = drawn(&mut region, &mut atlas);

    assert!(
        texts.contains(&"3".to_owned()),
        "interface_template_status.cc:489-492 puts the update count on the button; Melyth draws it beside the icon \
         because its painter has no icon overlay text (D-7919), got {texts:?}"
    );
    assert!(
        icons.contains(&"INTERNET".to_owned()),
        "interface_template_status.cc:473-476 draws ICON_INTERNET once updates are known, got {icons:?}"
    );

    let operators: Vec<String> =
        region.laid_out(&BAR_VIEW, &mut atlas).hits.targets.iter().map(|target| target.control_id.clone()).collect();

    assert!(
        operators.contains(&SHOW_FOR_UPDATE_OPERATOR.to_owned()),
        "interface_template_status.cc:485 runs EXTENSIONS_OT_userpref_show_for_update, got {operators:?}"
    );

    Ok(())
}

#[test]
fn the_indicator_offers_the_network_settings_while_online_access_is_off() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = StatusBarSnapshot { extensions_updates: Some(ExtensionsUpdates::Offline), ..viewport_snapshot() };
    let mut region = region_with(snapshot, &mut atlas);

    let (texts, icons) = drawn(&mut region, &mut atlas);
    let operators: Vec<String> =
        region.laid_out(&BAR_VIEW, &mut atlas).hits.targets.iter().map(|target| target.control_id.clone()).collect();

    assert!(
        icons.contains(&"INTERNET_OFFLINE".to_owned()) && operators.contains(&SHOW_ONLINE_OPERATOR.to_owned()),
        "interface_template_status.cc:450-466 draws ICON_INTERNET_OFFLINE running \
         EXTENSIONS_OT_userpref_show_online, got {icons:?} and {operators:?}"
    );
    assert!(!texts.contains(&"0".to_owned()), "the offline icon carries no count");

    Ok(())
}

const NARROW_BAR: RegionView = RegionView { width_points: 420.0, height_points: 22.0, scroll_y_points: 0.0 };

fn statistics_x(region: &mut StatusBarRegion, atlas: &mut GlyphAtlas) -> Option<f32> {
    region
        .laid_out(&NARROW_BAR, atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(text) if text.text.starts_with("Scene Collection") => Some(text.baseline_origin.x),
            _ => None,
        })
        .next()
}

fn wheel_over_bar(region: &mut StatusBarRegion, atlas: &mut GlyphAtlas, delta_x_points: f32) -> bool {
    let answered = region.respond(&RegionEvent::Scrolled {
        point: RegionPoint { x: 200.0, y: 10.0 },
        delta_x_points,
        delta_y_points: 0.0,
    });

    region.laid_out(&NARROW_BAR, atlas);

    answered.redraw
}

#[test]
fn a_status_bar_too_narrow_for_its_groups_scrolls_and_stops_at_both_ends() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = StatusBarRegion::new();

    region.adopt(viewport_snapshot());
    region.laid_out(&NARROW_BAR, &mut atlas);

    let start = statistics_x(&mut region, &mut atlas).ok_or("the statistics text is not drawn")?;

    assert!(!wheel_over_bar(&mut region, &mut atlas, 40.0), "the bar is already at its left end");
    assert_eq!(statistics_x(&mut region, &mut atlas), Some(start));
    assert!(wheel_over_bar(&mut region, &mut atlas, -40.0), "the wheel brings the hidden right end into view");
    assert_eq!(statistics_x(&mut region, &mut atlas), Some(start - 40.0));
    assert!(wheel_over_bar(&mut region, &mut atlas, -10_000.0));

    let furthest = statistics_x(&mut region, &mut atlas).ok_or("the statistics text is not drawn")?;

    assert!(furthest < start - 40.0, "the far end is past one notch");
    assert!(!wheel_over_bar(&mut region, &mut atlas, -40.0), "the bar stops at its right end");
    assert!(wheel_over_bar(&mut region, &mut atlas, 10_000.0));
    assert_eq!(statistics_x(&mut region, &mut atlas), Some(start), "the bar comes back to its left end");

    Ok(())
}
