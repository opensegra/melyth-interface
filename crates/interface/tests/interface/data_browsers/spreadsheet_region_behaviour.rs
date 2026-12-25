use melyth_engine_session::spreadsheet_fetch::SpreadsheetEvaluation;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use std::time::Instant;

use melyth_interface_draw::draw_list::DrawItem;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface::data_browsers::spreadsheet_commands::{SpreadsheetCommand, SpreadsheetFilterEdit};
use melyth_interface::data_browsers::spreadsheet_region::SpreadsheetRegion;
use melyth_interface::data_browsers::spreadsheet_snapshot::{
    SpreadsheetCell, SpreadsheetCellShown, SpreadsheetColumnShape, SpreadsheetDatasetRow,
    SpreadsheetFilterShown, SpreadsheetLoadedRows, SpreadsheetObject, SpreadsheetSnapshot,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::default_theme::default_theme;
use melyth_interface::layout::region_view::RegionView;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 900.0, height_points: 600.0, scroll_y_points: 0.0 };
const HEADER_POINTS: f32 = 26.0;
const DATASETS_WIDTH_POINTS: f32 = 150.0;
const FILTERS_WIDTH_POINTS: f32 = 280.0;
const CONTEXT_BLOCK_POINTS: f32 = 44.0;
const TOP_ROW_POINTS: f32 = 22.0;
const ROW_POINTS: f32 = 20.0;
const POSITION_WIDTH_POINTS: f32 = 228.0;
const ID_WIDTH_POINTS: f32 = 60.0;
const LAYOUT_BUDGET_MILLISECONDS: f64 = 1.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn dataset(id: &str, label: &str, count: usize, active: bool) -> SpreadsheetDatasetRow {
    SpreadsheetDatasetRow {
        id: Some(id.to_owned()),
        label: label.to_owned(),
        icon: "VERTEXSEL".to_owned(),
        depth: 1,
        count: Some(count),
        active,
        enabled: true,
        tooltip: None,
    }
}

fn mesh_snapshot(rows: usize) -> SpreadsheetSnapshot {
    let positions: Vec<SpreadsheetCell> = (0..rows)
        .map(|row| SpreadsheetCell {
            shown: SpreadsheetCellShown::Numbers(vec![
                format!("{:.3}", row as f32),
                "1.000".to_owned(),
                "-1.000".to_owned(),
            ]),
            tooltip: None,
        })
        .collect();
    let ids: Vec<SpreadsheetCell> = (0..rows)
        .map(|row| SpreadsheetCell {
            shown: SpreadsheetCellShown::Numbers(vec![row.to_string()]),
            tooltip: (row == 1).then(|| "Byte Color (sRGB encoded):\n255  0  0  255".to_owned()),
        })
        .collect();

    SpreadsheetSnapshot {
        object: Some(SpreadsheetObject { name: "Cube".to_owned(), icon: "OBJECT_DATA".to_owned() }),
        evaluation: SpreadsheetEvaluation::Evaluated,
        selection_filter_available: true,
        uses_filter: true,
        shows_datasets: true,
        shows_filters_panel: false,
        datasets: vec![
            SpreadsheetDatasetRow {
                id: None,
                label: "Mesh".to_owned(),
                icon: "MESH_DATA".to_owned(),
                enabled: true,
                ..SpreadsheetDatasetRow::default()
            },
            dataset("point", "Vertex", rows, true),
            dataset("edge", "Edge", 12, false),
        ],
        columns: vec![
            SpreadsheetColumnShape { name: "position".to_owned(), width_points: POSITION_WIDTH_POINTS, components: 3 },
            SpreadsheetColumnShape { name: "id".to_owned(), width_points: ID_WIDTH_POINTS, components: 1 },
        ],
        total_rows: rows,
        unfiltered_rows: None,
        loaded: SpreadsheetLoadedRows {
            first_row: 0,
            row_labels: (0..rows as u32).collect(),
            cells_by_column: vec![positions, ids],
        },
        filters: vec![SpreadsheetFilterShown {
            column: "position".to_owned(),
            values: vec![0.0, 0.0, 0.0],
            threshold: 0.01,
            enabled: true,
            expanded: true,
            column_found: true,
            is_decimal: true,
            ..SpreadsheetFilterShown::default()
        }],
        ..SpreadsheetSnapshot::default()
    }
}

fn region_with(snapshot: SpreadsheetSnapshot, atlas: &mut GlyphAtlas) -> SpreadsheetRegion {
    let mut region = SpreadsheetRegion::new();

    region.adopt(snapshot);
    region.laid_out(&VIEW, atlas);

    region
}

fn point(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn press_with(at: RegionPoint, clicks: u8) -> RegionEvent {
    RegionEvent::PointerPressed {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks,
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

fn target(region: &mut SpreadsheetRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<HitTarget> {
    region.laid_out(&VIEW, atlas).hits.targets.iter().find(|target| target.control_id == control_id).cloned()
}

fn centre_of(region: &mut SpreadsheetRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<RegionPoint> {
    let found = target(region, atlas, control_id)?;

    Some(point(found.rect.x + 0.5 * found.rect.width, found.rect.y + 0.5 * found.rect.height))
}

fn click(region: &mut SpreadsheetRegion, atlas: &mut GlyphAtlas, at: RegionPoint) -> Vec<RegionCommand> {
    region.respond(&moved(at));
    region.laid_out(&VIEW, atlas);

    let mut commands = region.respond(&press_with(at, 1)).commands;

    region.laid_out(&VIEW, atlas);
    commands.extend(region.respond(&release(at)).commands);

    commands
}

fn parsed(commands: &[RegionCommand]) -> Vec<SpreadsheetCommand> {
    commands.iter().filter_map(SpreadsheetCommand::of_region_command).collect()
}

fn texts(region: &mut SpreadsheetRegion, atlas: &mut GlyphAtlas) -> Vec<(String, f32, f32)> {
    region
        .laid_out(&VIEW, atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some((run.text.clone(), run.baseline_origin.x, run.baseline_origin.y)),
            _ => None,
        })
        .collect()
}

fn index_width(atlas: &mut GlyphAtlas, rows: usize) -> f32 {
    let digits = rows.saturating_sub(1).to_string().len() as f32;

    (digits * atlas.measure_width_points("0", 11.0) + 15.0).round()
}

#[test]
fn the_table_sits_beside_the_datasets_below_the_header() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(mesh_snapshot(50), &mut atlas);
    let index = index_width(&mut atlas, 50);
    let position_heading = target(&mut region, &mut atlas, "spreadsheet.column_heading:position");
    let id_heading = target(&mut region, &mut atlas, "spreadsheet.column_heading:id");
    let edge_dataset = target(&mut region, &mut atlas, "spreadsheet.change_spreadsheet_data_source:edge");
    let shown = texts(&mut region, &mut atlas);

    assert_eq!(position_heading.as_ref().map(|found| found.rect.x), Some(DATASETS_WIDTH_POINTS + index));
    assert_eq!(position_heading.as_ref().map(|found| found.rect.y), Some(HEADER_POINTS));
    assert_eq!(position_heading.as_ref().map(|found| found.rect.height), Some(TOP_ROW_POINTS));
    assert_eq!(id_heading.map(|found| found.rect.x), Some(DATASETS_WIDTH_POINTS + index + POSITION_WIDTH_POINTS));
    assert_eq!(
        edge_dataset.map(|found| (found.rect.x, found.rect.y)),
        Some((4.0, HEADER_POINTS + 4.0 + CONTEXT_BLOCK_POINTS + 2.0 * 20.0))
    );

    let first_row_top = HEADER_POINTS + TOP_ROW_POINTS;
    let row_label = shown.iter().find(|(text, _, y)| {
        text == "3" && *y > first_row_top + 3.0 * ROW_POINTS && *y <= first_row_top + 4.0 * ROW_POINTS
    });
    let visible_rows = (VIEW.height_points - HEADER_POINTS - 26.0 - TOP_ROW_POINTS) / ROW_POINTS;
    let row_labels =
        shown.iter().filter(|(_, x, _)| *x < DATASETS_WIDTH_POINTS + index && *x >= DATASETS_WIDTH_POINTS).count();

    assert!(row_label.is_some_and(|(_, x, _)| *x < DATASETS_WIDTH_POINTS + index));
    assert_eq!(row_labels, visible_rows.ceil() as usize);
    assert!(shown.iter().any(|(text, _, _)| text == "Rows: 50   |   Columns: 2"));
    assert!(shown.iter().any(|(text, _, _)| text == "Cube (Evaluated)"));

    Ok(())
}

#[test]
fn header_controls_answer_as_commands() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(mesh_snapshot(20), &mut atlas);
    let use_filter = centre_of(&mut region, &mut atlas, "spreadsheet.use_filter").ok_or("no Use Filter toggle")?;
    let selected_only =
        centre_of(&mut region, &mut atlas, "spreadsheet.show_only_selected").ok_or("no Selected Only toggle")?;
    let evaluation = centre_of(&mut region, &mut atlas, "spreadsheet.object_eval_state").ok_or("no evaluation menu")?;
    let edge = centre_of(&mut region, &mut atlas, "spreadsheet.change_spreadsheet_data_source:edge")
        .ok_or("no Edge dataset")?;

    let filter_commands = click(&mut region, &mut atlas, use_filter);
    let selected_commands = click(&mut region, &mut atlas, selected_only);
    let opened = click(&mut region, &mut atlas, evaluation);
    let chosen = region.respond(&RegionEvent::MenuChosen {
        control_id: "spreadsheet.object_eval_state".to_owned(),
        choice: MenuChoice::Value("ORIGINAL".to_owned()),
    });
    let edge_commands = click(&mut region, &mut atlas, edge);

    assert_eq!(parsed(&filter_commands), vec![SpreadsheetCommand::SetUseFilter(false)]);
    assert_eq!(parsed(&selected_commands), vec![SpreadsheetCommand::SetSelectedOnly(true)]);
    assert!(
        opened.iter().any(|command| matches!(command, RegionCommand::OpenMenu { options, .. } if options.len() == 3))
    );
    assert_eq!(parsed(&chosen.commands), vec![SpreadsheetCommand::SetEvaluation(SpreadsheetEvaluation::Original)]);
    assert_eq!(parsed(&edge_commands), vec![SpreadsheetCommand::ChooseDataset { id: "edge".to_owned() }]);

    Ok(())
}

#[test]
fn column_edges_resize_and_headings_move() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(mesh_snapshot(20), &mut atlas);
    let index = index_width(&mut atlas, 20);
    let edge_x = DATASETS_WIDTH_POINTS + index + POSITION_WIDTH_POINTS;
    let heading_y = HEADER_POINTS + 0.5 * TOP_ROW_POINTS;

    region.respond(&press_with(point(edge_x, heading_y), 1));
    region.respond(&moved(point(edge_x + 30.0, heading_y)));
    region.laid_out(&VIEW, &mut atlas);

    let live_id_heading = target(&mut region, &mut atlas, "spreadsheet.column_heading:id").map(|found| found.rect.x);
    let resized = region.respond(&release(point(edge_x + 30.0, heading_y)));

    let id_centre = edge_x + 0.5 * ID_WIDTH_POINTS;

    region.respond(&press_with(point(id_centre, heading_y), 1));
    region.respond(&moved(point(DATASETS_WIDTH_POINTS + index + 10.0, heading_y)));

    let moved_to_front = region.respond(&release(point(DATASETS_WIDTH_POINTS + index + 10.0, heading_y)));

    region.respond(&press_with(point(edge_x, heading_y), 1));

    let cancelled =
        region.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: KeyModifiers::default() });
    let after_cancel = region.respond(&release(point(edge_x + 50.0, heading_y)));

    region.laid_out(&VIEW, &mut atlas);

    let fitted = region.respond(&press_with(point(edge_x, heading_y), 2));
    let fitted_commands = parsed(&fitted.commands);

    assert_eq!(live_id_heading, Some(edge_x + 30.0));
    assert_eq!(
        parsed(&resized.commands),
        vec![SpreadsheetCommand::SetColumnWidth { name: "position".to_owned(), width_points: 258.0 }]
    );
    assert_eq!(
        parsed(&moved_to_front.commands),
        vec![SpreadsheetCommand::MoveColumn { name: "id".to_owned(), target: 0 }]
    );
    assert!(cancelled.redraw && cancelled.commands.is_empty());
    assert!(after_cancel.commands.is_empty());
    assert!(matches!(
        fitted_commands.as_slice(),
        [SpreadsheetCommand::SetColumnWidth { name, width_points }] if name == "position" && *width_points < 258.0 && *width_points > 60.0
    ));

    Ok(())
}

#[test]
fn row_filters_panel_adds_edits_and_removes() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = mesh_snapshot(20);

    snapshot.shows_filters_panel = true;

    let mut region = region_with(snapshot, &mut atlas);
    let add = target(&mut region, &mut atlas, "spreadsheet.add_row_filter_rule").ok_or("no Add Row Filter")?;
    let enabled = centre_of(&mut region, &mut atlas, "spreadsheet.row_filters.0.enabled").ok_or("no enabled box")?;
    let remove = centre_of(&mut region, &mut atlas, "spreadsheet.remove_row_filter_rule:0").ok_or("no remove button")?;
    let add_centre = point(add.rect.x + 0.5 * add.rect.width, add.rect.y + 0.5 * add.rect.height);
    let has_threshold = target(&mut region, &mut atlas, "spreadsheet.row_filters.0.threshold").is_some();
    let value_fields = (0..3)
        .filter_map(|component| {
            target(&mut region, &mut atlas, &format!("spreadsheet.row_filters.0.value.{component}"))
        })
        .count();

    let added = click(&mut region, &mut atlas, add_centre);
    let disabled = click(&mut region, &mut atlas, enabled);
    let removed = click(&mut region, &mut atlas, remove);

    assert_eq!(add.rect.x, VIEW.width_points - FILTERS_WIDTH_POINTS + 8.0);
    assert!(has_threshold);
    assert_eq!(value_fields, 3);
    assert_eq!(parsed(&added), vec![SpreadsheetCommand::AddRowFilter]);
    assert_eq!(
        parsed(&disabled),
        vec![SpreadsheetCommand::EditRowFilter { index: 0, edit: SpreadsheetFilterEdit::Enabled(false) }]
    );
    assert_eq!(parsed(&removed), vec![SpreadsheetCommand::RemoveRowFilter { index: 0 }]);

    Ok(())
}

#[test]
fn scrolling_is_clamped_and_names_the_wanted_rows() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(mesh_snapshot(1000), &mut atlas);
    let in_table = point(500.0, 200.0);
    let rows_height = VIEW.height_points - HEADER_POINTS - 26.0 - TOP_ROW_POINTS;

    let upward = region.respond(&RegionEvent::Scrolled { point: in_table, delta_x_points: 0.0, delta_y_points: 40.0 });

    region.respond(&RegionEvent::Scrolled { point: in_table, delta_x_points: 0.0, delta_y_points: -400.0 });

    let wanted = region.wanted_rows();

    region.respond(&RegionEvent::Scrolled { point: in_table, delta_x_points: 0.0, delta_y_points: -1.0e7 });

    assert!(!upward.redraw);
    assert_eq!(wanted, 20..(20 + (rows_height / ROW_POINTS).ceil() as usize));
    assert_eq!(region.scroll_points().1, 1000.0 * ROW_POINTS - rows_height);

    Ok(())
}

#[test]
fn hovering_a_cell_with_a_tooltip_shows_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(mesh_snapshot(20), &mut atlas);
    let cell = centre_of(&mut region, &mut atlas, "spreadsheet.cell:1:1").ok_or("no tooltip cell")?;

    region.respond(&moved(cell));

    assert_eq!(region.hovered_tooltip(), Some("Byte Color (sRGB encoded):\n255  0  0  255"));

    Ok(())
}

#[test]
fn a_hundred_thousand_rows_lay_out_within_budget() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(mesh_snapshot(100_000), &mut atlas);
    let in_table = point(500.0, 200.0);

    let mut timings_milliseconds: Vec<f64> = (0..21)
        .map(|attempt| {
            let delta = if attempt % 2 == 0 { -20.0 } else { 20.0 };

            region.respond(&RegionEvent::Scrolled { point: in_table, delta_x_points: 0.0, delta_y_points: delta });

            let started = Instant::now();
            let text_runs = region
                .laid_out(&VIEW, &mut atlas)
                .draw
                .items
                .iter()
                .filter(|drawn| matches!(drawn, DrawItem::Text(_)))
                .count();
            let elapsed = started.elapsed().as_secs_f64() * 1000.0;

            assert!(text_runs < 250, "{text_runs} text runs for one screen of rows");

            elapsed
        })
        .collect();

    timings_milliseconds.sort_by(f64::total_cmp);

    let median_milliseconds = timings_milliseconds[timings_milliseconds.len() / 2];

    println!("100,000-row spreadsheet laid out in {median_milliseconds:.3} ms (median of 21)");
    assert!(
        median_milliseconds < LAYOUT_BUDGET_MILLISECONDS,
        "100,000 rows took {median_milliseconds:.3} ms, budget {LAYOUT_BUDGET_MILLISECONDS} ms"
    );

    Ok(())
}

#[test]
fn commands_round_trip_through_their_ids() {
    let commands: Vec<RegionCommand> = [
        "spreadsheet.column_width:120.5:UV Map",
        "spreadsheet.column_move:2:a:b",
        "spreadsheet.change_spreadsheet_data_source:bundle_key:a\u{1f}b",
    ]
    .into_iter()
    .filter_map(PressedOperation::parsed)
    .map(|operation| RegionCommand::RunOperator { operation })
    .collect();

    assert_eq!(
        parsed(&commands),
        vec![
            SpreadsheetCommand::SetColumnWidth { name: "UV Map".to_owned(), width_points: 120.5 },
            SpreadsheetCommand::MoveColumn { name: "a:b".to_owned(), target: 2 },
            SpreadsheetCommand::ChooseDataset { id: "bundle_key:a\u{1f}b".to_owned() },
        ]
    );
    assert_eq!(PressedOperation::parsed("spreadsheet.column_width:-3:x"), None);
}

#[test]
fn the_header_holds_only_the_selected_only_and_filter_toggles() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(mesh_snapshot(10), &mut atlas);
    let evaluation = target(&mut region, &mut atlas, "spreadsheet.object_eval_state").ok_or("no evaluation menu")?;
    let selected_only = target(&mut region, &mut atlas, "spreadsheet.show_only_selected").ok_or("no selected only")?;
    let filter = target(&mut region, &mut atlas, "spreadsheet.use_filter").ok_or("no filter toggle")?;
    let header_texts: Vec<String> = texts(&mut region, &mut atlas)
        .into_iter()
        .filter(|(_, _, y)| *y <= HEADER_POINTS)
        .map(|(text, _, _)| text)
        .collect();

    assert!(evaluation.rect.y > HEADER_POINTS, "the evaluation menu is still in the header");
    assert!(evaluation.rect.x < DATASETS_WIDTH_POINTS, "the evaluation menu is not in the data-set region");
    assert_eq!(selected_only.rect.x, VIEW.width_points - 8.0 - 2.0 * 20.0);
    assert_eq!(filter.rect.x, VIEW.width_points - 8.0 - 20.0);
    assert!(header_texts.is_empty(), "the header still draws text: {header_texts:?}");

    Ok(())
}

#[test]
fn the_data_set_region_names_the_object_with_its_evaluation_state() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(mesh_snapshot(10), &mut atlas);
    let shown = texts(&mut region, &mut atlas);

    assert!(
        shown.iter().any(|(text, x, y)| text == "Cube (Evaluated)" && *x < DATASETS_WIDTH_POINTS && *y > HEADER_POINTS),
        "no object name in the data-set region: {shown:?}"
    );

    Ok(())
}

#[test]
fn the_table_metrics_follow_the_widget_unit() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(mesh_snapshot(50), &mut atlas);

    region.set_theme(InterfaceTheme { widget_unit_points: 30.0, ..*default_theme() });
    region.laid_out(&VIEW, &mut atlas);

    let heading = target(&mut region, &mut atlas, "spreadsheet.column_heading:position").ok_or("no heading")?;

    assert_eq!(heading.rect.height, 33.0);
    assert_eq!(heading.rect.y, 39.0);

    Ok(())
}

#[test]
fn the_table_shades_its_top_row_and_lines_from_the_region_background() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(mesh_snapshot(10), &mut atlas);
    let back = 0x28_u8 as f32 / 255.0;
    let shade = 11.0 / 255.0;
    let boxes: Vec<Rgba> = region
        .laid_out(&VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(shape) => Some(shape.fill_top),
            _ => None,
        })
        .collect();
    let lines: Vec<Rgba> = region
        .laid_out(&VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Line(segment) => Some(segment.colour),
            _ => None,
        })
        .collect();

    assert!(
        boxes.iter().any(|fill| (fill.red - (back + shade)).abs() < 0.001),
        "no top row shaded eleven steps above the background"
    );
    assert!(
        lines.iter().any(|colour| (colour.red - (back - shade)).abs() < 0.001),
        "no separating line shaded eleven steps below the background"
    );

    Ok(())
}

fn filter_snapshot(column: &str, column_found: bool) -> SpreadsheetSnapshot {
    let mut snapshot = mesh_snapshot(20);

    snapshot.shows_filters_panel = true;
    snapshot.filters = vec![SpreadsheetFilterShown {
        column: column.to_owned(),
        values: vec![0.0],
        threshold: 0.01,
        enabled: true,
        expanded: true,
        column_found,
        is_decimal: true,
        ..SpreadsheetFilterShown::default()
    }];

    snapshot
}

fn filter_labels(region: &mut SpreadsheetRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    texts(region, atlas)
        .into_iter()
        .filter(|(_, x, _)| *x > VIEW.width_points - FILTERS_WIDTH_POINTS)
        .map(|(text, _, _)| text)
        .collect()
}

#[test]
fn a_filter_naming_no_visible_column_lays_out_only_its_column_row() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut shown = region_with(filter_snapshot("position", true), &mut atlas);
    let mut missing = region_with(filter_snapshot("weight", false), &mut atlas);
    let mut unnamed = region_with(filter_snapshot("", false), &mut atlas);
    let settings_of = |region: &mut SpreadsheetRegion, atlas: &mut GlyphAtlas| {
        ["operation", "value.0", "threshold"]
            .into_iter()
            .filter(|field| target(region, atlas, &format!("spreadsheet.row_filters.0.{field}")).is_some())
            .count()
    };

    assert_eq!(settings_of(&mut shown, &mut atlas), 3);
    assert!(target(&mut shown, &mut atlas, "spreadsheet.row_filters.0.column").is_some());
    assert_eq!(settings_of(&mut missing, &mut atlas), 0, "a filter with no visible column still laid out its body");
    assert!(
        target(&mut missing, &mut atlas, "spreadsheet.row_filters.0.column").is_some(),
        "the column field is the one row such a filter keeps"
    );
    assert!(!filter_labels(&mut missing, &mut atlas).iter().any(|text| text == "Operation" || text == "Threshold"));
    assert_eq!(settings_of(&mut unnamed, &mut atlas), 0);

    Ok(())
}

#[test]
fn the_filters_panel_is_greyed_when_use_filter_is_off_and_says_nothing_more() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = filter_snapshot("position", true);

    snapshot.uses_filter = false;

    let mut region = region_with(snapshot, &mut atlas);
    let add = target(&mut region, &mut atlas, "spreadsheet.add_row_filter_rule").ok_or("no Add Row Filter")?;
    let enabled = target(&mut region, &mut atlas, "spreadsheet.row_filters.0.enabled").ok_or("no enabled box")?;
    let column = target(&mut region, &mut atlas, "spreadsheet.row_filters.0.column").ok_or("no column field")?;
    let remove = target(&mut region, &mut atlas, "spreadsheet.remove_row_filter_rule:0").ok_or("no remove button")?;
    let labels = filter_labels(&mut region, &mut atlas);

    assert!(!add.enabled, "Add Row Filter is still live with Use Filter off");
    assert!(!enabled.enabled, "the filter's own box is still live with Use Filter off");
    assert!(!column.enabled, "the filter's column field is still live with Use Filter off");
    assert!(!remove.enabled, "the filter's remove button is still live with Use Filter off");
    assert!(
        !labels.iter().any(|text| text.contains("Use Filter") || text.contains("Filters are off")),
        "the panel still explains itself, which the reference never does: {labels:?}"
    );

    Ok(())
}

#[test]
fn a_filter_the_person_turned_off_greys_its_body_but_not_its_heading() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = filter_snapshot("position", true);

    snapshot.filters[0].enabled = false;

    let mut region = region_with(snapshot, &mut atlas);
    let enabled = target(&mut region, &mut atlas, "spreadsheet.row_filters.0.enabled").ok_or("no enabled box")?;
    let column = target(&mut region, &mut atlas, "spreadsheet.row_filters.0.column").ok_or("no column field")?;

    assert!(enabled.enabled, "a filter that is off can still be turned back on");
    assert!(!column.enabled, "a filter that is off still offers its settings");

    Ok(())
}

#[test]
fn selected_only_waits_for_a_selection_the_filter_can_use() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut away = mesh_snapshot(20);

    away.selection_filter_available = false;

    let mut without = region_with(away, &mut atlas);
    let mut editing = region_with(mesh_snapshot(20), &mut atlas);
    let greyed = target(&mut without, &mut atlas, "spreadsheet.show_only_selected").ok_or("no selected only")?;
    let live = target(&mut editing, &mut atlas, "spreadsheet.show_only_selected").ok_or("no selected only")?;
    let filter = target(&mut without, &mut atlas, "spreadsheet.use_filter").ok_or("no filter toggle")?;
    let at = point(greyed.rect.x + 0.5 * greyed.rect.width, greyed.rect.y + 0.5 * greyed.rect.height);
    let pressed = click(&mut without, &mut atlas, at);

    assert!(!greyed.enabled, "Selected Only is live without a selection the filter can use");
    assert!(live.enabled, "Selected Only is dead in Edit Mode");
    assert!(filter.enabled, "Use Filter follows Selected Only's availability");
    assert_eq!(parsed(&pressed), Vec::new(), "a greyed Selected Only still answered");

    Ok(())
}

#[test]
fn the_index_column_fits_the_rows_the_filter_hid() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = mesh_snapshot(7);

    snapshot.unfiltered_rows = Some(1200);

    let mut region = region_with(snapshot, &mut atlas);
    let heading = target(&mut region, &mut atlas, "spreadsheet.column_heading:position").ok_or("no heading")?;

    assert_eq!(heading.rect.x, DATASETS_WIDTH_POINTS + index_width(&mut atlas, 1200));

    Ok(())
}

#[test]
fn internal_attributes_is_a_spreadsheet_property() {
    let commands = [
        RegionCommand::SetProperty {
            field: "spreadsheet.show_internal_attributes".into(),
            value: ShownValue::Flag(true),
            gesture: None,
        },
        RegionCommand::SetProperty {
            field: "spreadsheet.show_internal_attributes".into(),
            value: ShownValue::Flag(false),
            gesture: None,
        },
    ];

    assert_eq!(
        parsed(&commands),
        vec![
            SpreadsheetCommand::SetShowsInternalAttributes(true),
            SpreadsheetCommand::SetShowsInternalAttributes(false),
        ]
    );
}

#[test]
fn a_choice_menu_draws_the_reference_s_chevron_pair_and_no_disclosure_icon() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(mesh_snapshot(3), &mut atlas);
    let laid = region.laid_out(&VIEW, &mut atlas);
    let triangles = laid.draw.items.iter().filter(|draw_item| matches!(draw_item, DrawItem::MenuChevron(_))).count();
    let disclosures = laid
        .draw
        .items
        .iter()
        .filter(|draw_item| matches!(draw_item, DrawItem::Icon(mark) if mark.icon == "DOWNARROW_HLT"))
        .count();

    assert!(
        triangles >= 1,
        "a choice menu is a ButtonType::Menu with text, which popover_widget_type sends to widget_menubut \
         and its chevron (interface_widgets.cc:5489-5503, :4171-4173), got {triangles}"
    );
    assert_eq!(
        disclosures, 0,
        "ICON_DOWNARROW_HLT belongs to panel disclosure alone (interface_panel.cc:1151), and this \
         snapshot holds no filter rows, so nothing here may draw it, got {disclosures}"
    );

    Ok(())
}
