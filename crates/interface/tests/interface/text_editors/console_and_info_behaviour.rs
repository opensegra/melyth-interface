use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::text_editors::console_region::ConsoleRegion;
use melyth_interface::text_editors::console_snapshot::{ConsoleLine, ConsoleLineKind, ConsoleSnapshot};
use melyth_interface::text_editors::info_region::InfoRegion;
use melyth_interface::text_editors::info_snapshot::{InfoRow, InfoRowKind, InfoSnapshot};
use melyth_interface::text_editors::text_editors_operators::{
    CONSOLE_PROMPT_CONTROL, ConsoleOperator, InfoOperator, InfoSelectAll,
};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 500.0, height_points: 300.0, scroll_y_points: 0.0 };
const HEADER_HEIGHT: f32 = 26.0;
const INFO_ROW_HEIGHT: f32 = 17.0 + 2.0 * 0.4 * 17.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn point(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn press(at: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button: LogicalPointerButton::Primary, modifiers, clicks: 1 }
}

fn release(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    }
}

fn key(name: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers: KeyModifiers::default() }
}

fn run_ids(commands: &[RegionCommand]) -> Vec<String> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => Some(operation.control_id()),
            _ => None,
        })
        .collect()
}

fn console_snapshot(executes: bool) -> ConsoleSnapshot {
    ConsoleSnapshot {
        scrollback: vec![
            ConsoleLine { kind: ConsoleLineKind::Output, text: "PYTHON INTERACTIVE CONSOLE".to_owned() },
            ConsoleLine { kind: ConsoleLineKind::Error, text: "NameError: name 'x' is not defined".to_owned() },
        ],
        executes,
        arrives: "#157".to_owned(),
        ..ConsoleSnapshot::default()
    }
}

#[test]
fn console_edits_its_prompt_and_executes_lines_with_history() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ConsoleRegion::new();

    region.adopt(console_snapshot(true));
    region.laid_out(&REGION_VIEW, &mut atlas);

    let focus = region.respond(&press(point(100.0, 289.0), KeyModifiers::default())).commands;

    assert_eq!(focus, vec![RegionCommand::StartTextEditing { control_id: CONSOLE_PROMPT_CONTROL.to_owned() }]);

    region.respond(&RegionEvent::TextTyped { text: "print(2)".to_owned() });
    region.respond(&key("left"));
    region.respond(&key("delete"));
    region.respond(&RegionEvent::TextTyped { text: "1".to_owned() });
    assert_eq!(region.input_line(), "print(1)");

    let executed = run_ids(&region.respond(&key("return")).commands);

    assert_eq!(executed, vec![ConsoleOperator::Execute { line: "print(1)".to_owned() }.operator_id()]);
    assert_eq!(region.input_line(), "");

    region.respond(&key("up"));
    assert_eq!(region.input_line(), "print(1)");
    region.respond(&key("down"));
    assert_eq!(region.input_line(), "");

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let texts: Vec<&str> = laid
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) => Some(run.text.as_str()),
            DrawItem::StyledText(styled) => Some(styled.run.text.as_str()),
            _ => None,
        })
        .collect();

    assert!(texts.contains(&">>> "));
    assert!(texts.contains(&"NameError: name 'x' is not defined"));

    Ok(())
}

#[test]
fn console_without_python_ignores_typing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ConsoleRegion::new();

    region.adopt(console_snapshot(false));
    region.laid_out(&REGION_VIEW, &mut atlas);

    assert!(region.respond(&press(point(100.0, 289.0), KeyModifiers::default())).commands.is_empty());
    region.respond(&RegionEvent::TextTyped { text: "print(1)".to_owned() });
    assert_eq!(region.input_line(), "");
    assert!(!region.is_focused());

    Ok(())
}

fn info_snapshot(selected: &[i64]) -> InfoSnapshot {
    let kinds = [InfoRowKind::Operation, InfoRowKind::Info, InfoRowKind::Warning, InfoRowKind::Error];

    InfoSnapshot {
        reports: kinds
            .iter()
            .enumerate()
            .map(|(index, kind)| InfoRow {
                id: index as i64 + 10,
                kind: *kind,
                text: format!("Report {index}"),
                selected: selected.contains(&(index as i64 + 10)),
            })
            .collect(),
        empty_message: "Each operation you run, and each problem, is listed here.".to_owned(),
    }
}

fn row_centre(index: usize) -> RegionPoint {
    point(200.0, HEADER_HEIGHT + INFO_ROW_HEIGHT * index as f32 + 0.5 * INFO_ROW_HEIGHT)
}

#[test]
fn info_rows_pick_extend_and_select_ranges() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = InfoRegion::new();

    region.adopt(info_snapshot(&[]));
    region.laid_out(&REGION_VIEW, &mut atlas);

    region.respond(&press(row_centre(1), KeyModifiers::default()));

    let picked = run_ids(&region.respond(&release(row_centre(1))).commands);

    assert_eq!(picked, vec![InfoOperator::Pick { id: 11, extend: false }.operator_id()]);

    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };

    region.respond(&press(row_centre(3), shift));

    let extended = run_ids(&region.respond(&release(row_centre(3))).commands);

    assert_eq!(extended, vec![InfoOperator::Pick { id: 13, extend: true }.operator_id()]);

    region.respond(&key("b"));
    assert!(region.is_box_armed());
    region.respond(&press(row_centre(0), KeyModifiers::default()));

    let dragged = run_ids(
        &region
            .respond(&RegionEvent::PointerMoved { point: row_centre(2), modifiers: KeyModifiers::default() })
            .commands,
    );
    let range = InfoOperator::SelectRange { start: Some(10), end: Some(12), adds: true };

    assert_eq!(dragged, vec![range.operator_id()]);
    assert_eq!(InfoOperator::parse(&range.operator_id()), Some(range));
    assert!(run_ids(&region.respond(&release(row_centre(2))).commands).is_empty());
    assert!(!region.is_box_armed());

    Ok(())
}

#[test]
fn info_keys_select_delete_and_copy() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = InfoRegion::new();

    region.adopt(info_snapshot(&[]));
    region.laid_out(&REGION_VIEW, &mut atlas);

    assert_eq!(
        run_ids(&region.respond(&key("a")).commands),
        vec![InfoOperator::SelectAll(InfoSelectAll::Select).operator_id()]
    );
    assert!(region.respond(&key("x")).commands.is_empty());

    region.adopt(info_snapshot(&[12]));
    assert_eq!(run_ids(&region.respond(&key("x")).commands), vec![InfoOperator::Delete.operator_id()]);

    let copy = RegionEvent::KeyPressed {
        key: "c".to_owned(),
        modifiers: KeyModifiers { command: true, ..KeyModifiers::default() },
    };

    assert_eq!(run_ids(&region.respond(&copy).commands), vec![InfoOperator::Copy.operator_id()]);

    let deselect = RegionEvent::KeyPressed {
        key: "a".to_owned(),
        modifiers: KeyModifiers { option: true, ..KeyModifiers::default() },
    };

    assert_eq!(
        run_ids(&region.respond(&deselect).commands),
        vec![InfoOperator::SelectAll(InfoSelectAll::Deselect).operator_id()]
    );

    Ok(())
}

#[test]
fn info_shows_icons_and_the_empty_message() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = InfoRegion::new();

    region.adopt(info_snapshot(&[]));

    let icons: Vec<String> = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Icon(mark) => Some(mark.icon.clone()),
            _ => None,
        })
        .collect();

    for expected in ["CHECKMARK", "INFO", "ERROR", "CANCEL"] {
        assert!(icons.iter().any(|icon| icon == expected), "missing {expected} in {icons:?}");
    }

    region.adopt(InfoSnapshot { reports: Vec::new(), ..info_snapshot(&[]) });

    let shows_message =
        region.laid_out(&REGION_VIEW, &mut atlas).draw.items.iter().any(
            |draw_item| matches!(draw_item, DrawItem::Text(run) if run.text.starts_with("Each operation you run")),
        );

    assert!(shows_message);

    Ok(())
}

#[test]
fn info_follows_new_reports_at_the_bottom() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = InfoRegion::new();
    let many = |count: i64| InfoSnapshot {
        reports: (0..count).map(|id| InfoRow { id, text: format!("Step {id}"), ..InfoRow::default() }).collect(),
        ..InfoSnapshot::default()
    };

    region.laid_out(&REGION_VIEW, &mut atlas);
    region.adopt(many(40));

    let body_height = REGION_VIEW.height_points - HEADER_HEIGHT;
    let bottom = |rows: i64| rows as f32 * INFO_ROW_HEIGHT + 9.0 - body_height;

    assert!((region.scroll_y_points() - bottom(40)).abs() < 1.0e-3);

    region.adopt(many(41));
    assert!((region.scroll_y_points() - bottom(41)).abs() < 1.0e-3);

    region.respond(&RegionEvent::Scrolled { point: point(100.0, 100.0), delta_x_points: 0.0, delta_y_points: 200.0 });

    let scrolled = region.scroll_y_points();

    region.adopt(many(42));
    assert!((region.scroll_y_points() - scrolled).abs() < 1.0e-3);

    Ok(())
}

#[test]
fn console_scrollback_selects_by_dragging_and_copies() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ConsoleRegion::new();

    region.adopt(console_snapshot(false));
    region.laid_out(&REGION_VIEW, &mut atlas);

    let line_height = region.line_height_points();
    let prompt_top = REGION_VIEW.height_points - 4.0 - line_height;
    let error_row_y = prompt_top - 0.5 * line_height;
    let banner_row_y = prompt_top - 1.5 * line_height;

    region.respond(&press(point(4.5, banner_row_y), KeyModifiers::default()));
    region.respond(&RegionEvent::PointerMoved { point: point(490.0, error_row_y), modifiers: KeyModifiers::default() });
    region.respond(&release(point(490.0, error_row_y)));
    assert_eq!(
        region.selected_scrollback().as_deref(),
        Some("PYTHON INTERACTIVE CONSOLE\nNameError: name 'x' is not defined")
    );

    let copy = RegionEvent::KeyPressed {
        key: "c".to_owned(),
        modifiers: KeyModifiers { command: true, ..KeyModifiers::default() },
    };
    let copied = run_ids(&region.respond(&copy).commands);
    let expected =
        ConsoleOperator::Copy { text: "PYTHON INTERACTIVE CONSOLE\nNameError: name 'x' is not defined".to_owned() };

    assert_eq!(copied, vec![expected.operator_id()]);

    region.respond(&press(point(200.0, banner_row_y), KeyModifiers::default()));
    region.respond(&release(point(200.0, banner_row_y)));
    assert_eq!(region.selected_scrollback(), None);

    let control = KeyModifiers { control: true, ..KeyModifiers::default() };

    region.respond(&RegionEvent::ModifiedScroll {
        point: point(100.0, 100.0),
        delta_x_points: 0.0,
        delta_y_points: 2.0,
        modifiers: control,
    });
    assert_eq!(region.line_height_points(), 15.0);

    Ok(())
}

#[test]
fn console_without_python_shows_only_its_disabled_prompt_and_names_its_arrival() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ConsoleRegion::new();

    region.adopt(ConsoleSnapshot { scrollback: Vec::new(), ..console_snapshot(false) });

    let shown: Vec<String> = region
        .laid_out(&REGION_VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::StyledText(styled) if styled.run.baseline_origin.y > HEADER_HEIGHT => {
                Some(styled.run.text.clone())
            }
            _ => None,
        })
        .collect();

    assert_eq!(shown, [">>> "]);

    let over_prompt =
        region.respond(&RegionEvent::PointerMoved { point: point(40.0, 289.0), modifiers: KeyModifiers::default() });

    assert_eq!(over_prompt.tooltip.as_deref(), Some("Python Console arrives with #157"));

    region.adopt(ConsoleSnapshot {
        scrollback: Vec::new(),
        arrives: String::new(),
        needs_python: Some("Python 3.13 was not found.".to_owned()),
        ..console_snapshot(false)
    });
    region.laid_out(&REGION_VIEW, &mut atlas);

    let without_python =
        region.respond(&RegionEvent::PointerMoved { point: point(40.0, 289.0), modifiers: KeyModifiers::default() });

    assert_eq!(without_python.tooltip.as_deref(), Some("Python Console: Python 3.13 was not found."));

    let over_scrollback =
        region.respond(&RegionEvent::PointerMoved { point: point(40.0, 120.0), modifiers: KeyModifiers::default() });

    assert_eq!(over_scrollback.tooltip, None);

    Ok(())
}

#[test]
fn the_info_zebra_stripes_count_from_the_newest_report() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let row_shades = |count: usize, atlas: &mut GlyphAtlas| {
        let mut region = InfoRegion::new();
        let reports = (0..count)
            .map(|index| InfoRow { id: index as i64, text: format!("Step {index}"), ..InfoRow::default() })
            .collect();

        region.adopt(InfoSnapshot { reports, ..info_snapshot(&[]) });

        let mut rows: Vec<(f32, f32)> = region
            .laid_out(&REGION_VIEW, atlas)
            .draw
            .items
            .iter()
            .filter_map(|draw_item| match draw_item {
                DrawItem::RoundBox(shape) if shape.rect.height == INFO_ROW_HEIGHT => {
                    Some((shape.rect.y, shape.fill_top.red))
                }
                _ => None,
            })
            .collect();

        rows.sort_by(|first, second| first.0.total_cmp(&second.0));

        rows.into_iter().map(|(_, red)| red).collect::<Vec<f32>>()
    };
    let four = row_shades(4, &mut atlas);
    let three = row_shades(3, &mut atlas);

    assert_eq!(four.len(), 4);
    assert_eq!(three.len(), 3);
    assert!(four[3] < four[2], "the newest report takes the darker stripe");
    assert!(three[2] < three[1], "the newest report takes the darker stripe whatever the count");
    assert!((four[3] - three[2]).abs() < 1e-6, "the stripe under the newest report does not flip with the count");

    Ok(())
}

#[test]
fn the_console_prompt_wraps_its_long_input_and_keeps_the_cursor_on_its_own_row() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ConsoleRegion::new();
    let narrow = RegionView { width_points: 140.0, height_points: 300.0, scroll_y_points: 0.0 };
    let typed = "bpy.data.objects['Cube'].location.x = 1.0";

    region.adopt(ConsoleSnapshot { scrollback: Vec::new(), ..console_snapshot(true) });
    region.laid_out(&narrow, &mut atlas);
    region.respond(&press(point(40.0, 289.0), KeyModifiers::default()));
    region.respond(&RegionEvent::TextTyped { text: typed.to_owned() });

    let line_height = region.line_height_points();
    let laid_out = region.laid_out(&narrow, &mut atlas);
    let mut rows: Vec<(f32, String)> = laid_out
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::StyledText(styled) if styled.run.baseline_origin.y > HEADER_HEIGHT => {
                Some((styled.run.baseline_origin.y, styled.run.text.clone()))
            }
            _ => None,
        })
        .collect();
    let cursor_tops: Vec<f32> = laid_out
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::RoundBox(shape) if (shape.rect.width - 2.0).abs() < 1e-6 && shape.rect.y > HEADER_HEIGHT => {
                Some(shape.rect.y)
            }
            _ => None,
        })
        .collect();

    rows.sort_by(|first, second| first.0.total_cmp(&second.0));

    let texts: Vec<String> = rows.iter().map(|(_, text)| text.clone()).collect();

    assert!(texts.len() > 1, "a line too long for the region fills more than one row: {texts:?}");
    assert_eq!(texts.concat(), format!(">>> {typed}"));

    let top_row = rows.first().expect("a prompt row").0;
    let bottom_row = rows.last().expect("a prompt row").0;

    assert!(
        (bottom_row - top_row - (texts.len() - 1) as f32 * line_height).abs() < 1.5,
        "the wrapped rows sit one line apart"
    );
    assert_eq!(cursor_tops.len(), 1, "one cursor is drawn");
    assert!(
        cursor_tops[0] > bottom_row - line_height,
        "the cursor follows the wrapped text onto the last row: {cursor_tops:?}"
    );

    Ok(())
}

#[test]
fn the_console_font_size_follows_the_reference_s_own_range() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ConsoleRegion::new();
    let control = KeyModifiers { control: true, ..KeyModifiers::default() };
    let zoom = |delta_y_points: f32| RegionEvent::ModifiedScroll {
        point: point(100.0, 100.0),
        delta_x_points: 0.0,
        delta_y_points,
        modifiers: control,
    };

    region.adopt(console_snapshot(true));
    region.laid_out(&REGION_VIEW, &mut atlas);

    assert_eq!(region.font_size_points(), 14.0);
    assert_eq!(region.line_height_points(), 14.0);

    for _ in 0..20 {
        region.respond(&zoom(-1.0));
    }

    assert_eq!(region.font_size_points(), 1.0);

    for _ in 0..40 {
        region.respond(&zoom(1.0));
    }

    assert_eq!(region.font_size_points(), 41.0);
    assert_eq!(region.line_height_points(), 41.0);

    Ok(())
}
