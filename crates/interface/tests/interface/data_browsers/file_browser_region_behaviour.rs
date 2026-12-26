use melyth_action_values::asset_catalog::data_block::AssetIdType;
use melyth_action_values::operator_connection::OperatorId;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;

use melyth_interface::data_browsers::file_browser_commands::{
    BrowserBoxMode, BrowserWalk, BrowserWalkDirection, FileBrowserCommand,
};
use melyth_interface::data_browsers::file_browser_region::FileBrowserRegion;
use melyth_interface::data_browsers::file_browser_snapshot::{
    BrowserChoice, BrowserDisplayMode, BrowserEntry, BrowserKind, BrowserKindFilter, BrowserPlace, BrowserPlaceSection,
    BrowserSortColumn, FileBrowserSnapshot,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::drag_payload::{DragPayload, DraggedAsset, DraggedAssetSource};
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::recorded_tables::recorded_menu;
use melyth_interface_draw::draw_list::{DrawItem, PictureId};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 900.0, height_points: 600.0, scroll_y_points: 0.0 };
const BARS_POINTS: f32 = 26.0 + 34.0;
const PLACES_WIDTH_POINTS: f32 = 150.0;
const ROW_POINTS: f32 = 20.0;
const ENTRIES_TOP: f32 = BARS_POINTS + ROW_POINTS;
const LAYOUT_BUDGET_MILLISECONDS: f64 = 1.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn entry(index: usize) -> BrowserEntry {
    let is_directory = index < 3;

    BrowserEntry {
        path: format!("/Users/someone/Work/item {index}"),
        name: format!("item {index}"),
        icon: if is_directory { "FILE_FOLDER".to_owned() } else { "FILE_IMAGE".to_owned() },
        is_directory,
        is_hidden: index == 2,
        size_text: if is_directory { String::new() } else { "12 KB".to_owned() },
        date_text: "2026-11-12 09:30".to_owned(),
        tooltip: if is_directory { "Double-click to open this folder".to_owned() } else { format!("item {index}") },
        selected: index == 1,
        thumbnail: (!is_directory).then_some(PictureId(index as u64)),
        dragged: None,
    }
}

fn files_snapshot(count: usize) -> FileBrowserSnapshot {
    FileBrowserSnapshot {
        kind: BrowserKind::Files,
        directory: "/Users/someone/Work".to_owned(),
        can_go_back: true,
        can_go_up: true,
        thumbnail_points: 96.0,
        recursion: "NONE".to_owned(),
        recursions: vec![BrowserChoice { identifier: "NONE".to_owned(), title: "None".to_owned(), arrives: None }],
        shows_size: true,
        shows_date: true,
        filters_files: true,
        kind_filters: vec![BrowserKindFilter {
            identifier: "image".to_owned(),
            title: "Image Files".to_owned(),
            icon: "FILE_IMAGE".to_owned(),
            shown: true,
        }],
        shows_places: true,
        shows_path_bar: true,
        places: vec![
            BrowserPlaceSection {
                title: "System".to_owned(),
                places: vec![BrowserPlace {
                    title: "Home".to_owned(),
                    icon: "HOME".to_owned(),
                    path: "/Users/someone".to_owned(),
                    current: false,
                    enabled: true,
                    depth: 0,
                }],
                adds_bookmark: false,
            },
            BrowserPlaceSection { title: "Bookmarks".to_owned(), places: Vec::new(), adds_bookmark: true },
        ],
        entries: (0..count).map(entry).collect(),
        active: Some(1),
        empty_note: "This folder is empty.".to_owned(),
        ..FileBrowserSnapshot::default()
    }
}

fn region_with(snapshot: FileBrowserSnapshot, atlas: &mut GlyphAtlas) -> FileBrowserRegion {
    let mut region = FileBrowserRegion::new();

    region.adopt(snapshot);
    region.laid_out(&VIEW, atlas);

    region
}

fn point(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn press(at: RegionPoint, modifiers: KeyModifiers, clicks: u8) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button: LogicalPointerButton::Primary, modifiers, clicks }
}

fn release(at: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerReleased { point: at, button: LogicalPointerButton::Primary, modifiers }
}

fn moved(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point: at, modifiers: KeyModifiers::default() }
}

fn target(region: &mut FileBrowserRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<HitTarget> {
    region.laid_out(&VIEW, atlas).hits.targets.iter().find(|target| target.control_id == control_id).cloned()
}

fn centre_of(region: &mut FileBrowserRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<RegionPoint> {
    let found = target(region, atlas, control_id)?;

    Some(point(found.rect.x + 0.5 * found.rect.width, found.rect.y + 0.5 * found.rect.height))
}

fn centre_of_option(
    region: &mut FileBrowserRegion,
    atlas: &mut GlyphAtlas,
    path: &str,
    element: Option<usize>,
) -> Option<RegionPoint> {
    let found = region.laid_out(&VIEW, atlas).hits.targets.iter().find(|target| {
        target.control_id == path
            && matches!(target.action, HitAction::SetProperty { element: Some(at), .. } if Some(usize::from(at)) == element)
    })?;

    Some(point(found.rect.x + 0.5 * found.rect.width, found.rect.y + 0.5 * found.rect.height))
}

fn click_with(
    region: &mut FileBrowserRegion,
    atlas: &mut GlyphAtlas,
    at: RegionPoint,
    modifiers: KeyModifiers,
) -> Vec<FileBrowserCommand> {
    region.respond(&moved(at));
    region.laid_out(&VIEW, atlas);

    let mut commands = region.respond(&press(at, modifiers, 1)).commands;

    region.laid_out(&VIEW, atlas);
    commands.extend(region.respond(&release(at, modifiers)).commands);

    parsed(&commands)
}

fn click(region: &mut FileBrowserRegion, atlas: &mut GlyphAtlas, at: RegionPoint) -> Vec<FileBrowserCommand> {
    click_with(region, atlas, at, KeyModifiers::default())
}

fn parsed(commands: &[RegionCommand]) -> Vec<FileBrowserCommand> {
    commands.iter().filter_map(FileBrowserCommand::of_region_command).collect()
}

fn entry_centre(index: usize) -> RegionPoint {
    point(PLACES_WIDTH_POINTS + 100.0, ENTRIES_TOP + index as f32 * ROW_POINTS + 10.0)
}

#[test]
fn the_list_sits_beside_the_places_below_the_bars() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(files_snapshot(30), &mut atlas);
    let second = target(&mut region, &mut atlas, "file.entry:1").ok_or("no second entry")?;
    let home = target(&mut region, &mut atlas, "file.select_bookmark:/Users/someone").ok_or("no Home place")?;
    let back = target(&mut region, &mut atlas, OperatorId::FILE_PREVIOUS.idname()).ok_or("no Back button")?;
    let forward = target(&mut region, &mut atlas, OperatorId::FILE_NEXT.idname()).ok_or("no Forward button")?;
    let name_head = target(&mut region, &mut atlas, "file.sort_column:FILE_SORT_ALPHA").ok_or("no Name heading")?;
    let directory = target(&mut region, &mut atlas, "file_browser.directory").ok_or("no directory field")?;
    let texts: Vec<String> = region
        .laid_out(&VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect();

    assert_eq!(
        (second.rect.x, second.rect.y, second.rect.height),
        (PLACES_WIDTH_POINTS, ENTRIES_TOP + ROW_POINTS, ROW_POINTS)
    );
    assert_eq!(second.tooltip.as_deref(), Some("Double-click to open this folder"));
    assert_eq!((home.rect.x, home.rect.y), (4.0, BARS_POINTS + 4.0 + ROW_POINTS));
    assert!(back.enabled && !forward.enabled);
    assert_eq!(name_head.rect.y, BARS_POINTS);
    assert!(directory.rect.width >= 80.0);
    assert!(texts.iter().any(|text| text == "Date Modified"));
    assert!(texts.iter().any(|text| text == "12 KB"));
    assert_eq!(texts.iter().filter(|text| text.starts_with("item ")).count(), 26);

    Ok(())
}

#[test]
fn clicks_select_extend_fill_and_open() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(files_snapshot(30), &mut atlas);
    let command = KeyModifiers { command: true, ..KeyModifiers::default() };
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };

    let plain = click(&mut region, &mut atlas, entry_centre(2));
    let extended = click_with(&mut region, &mut atlas, entry_centre(4), command);
    let filled = click_with(&mut region, &mut atlas, entry_centre(6), shift);
    let opened = region.respond(&press(entry_centre(0), KeyModifiers::default(), 2));
    let below = point(PLACES_WIDTH_POINTS + 100.0, VIEW.height_points - 5.0);
    let mut short = files_snapshot(3);

    short.entries.truncate(3);
    region.adopt(short);
    region.laid_out(&VIEW, &mut atlas);

    let emptied = click(&mut region, &mut atlas, below);

    assert_eq!(plain, vec![FileBrowserCommand::Select { index: 2, extend: false, fill: false }]);
    assert_eq!(extended, vec![FileBrowserCommand::Select { index: 4, extend: true, fill: false }]);
    assert_eq!(filled, vec![FileBrowserCommand::Select { index: 6, extend: false, fill: true }]);
    assert_eq!(
        parsed(&opened.commands),
        vec![
            FileBrowserCommand::Select { index: 0, extend: false, fill: false },
            FileBrowserCommand::Open { index: 0 }
        ]
    );
    assert_eq!(emptied, vec![FileBrowserCommand::SelectNone]);

    Ok(())
}

#[test]
fn a_drag_box_selects_the_entries_it_touches() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(files_snapshot(30), &mut atlas);
    let start = entry_centre(2);
    let end = point(entry_centre(5).x + 40.0, entry_centre(5).y);

    region.respond(&press(start, KeyModifiers::default(), 1));

    let dragged = region.respond(&moved(end));
    let drawn_box = region.laid_out(&VIEW, &mut atlas).draw.items.iter().any(|drawn| {
        matches!(drawn, DrawItem::RoundBox(round_box) if round_box.rect.y == start.y && round_box.rect.max_y() == end.y)
    });
    let released = region.respond(&release(end, KeyModifiers { shift: true, ..KeyModifiers::default() }));

    assert!(dragged.redraw);
    assert!(drawn_box);
    assert_eq!(
        parsed(&released.commands),
        vec![FileBrowserCommand::BoxSelect { indices: BTreeSet::from([2, 3, 4, 5]), mode: BrowserBoxMode::Add }]
    );

    Ok(())
}

#[test]
fn an_asset_is_selected_by_a_click_and_carried_by_a_drag() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let chair = Arc::new(DraggedAsset {
        name: "Chair".to_owned(),
        id_type: AssetIdType::Object,
        source: DraggedAssetSource::ThisProject { data_block: 7 },
    });
    let mut snapshot = files_snapshot(30);

    snapshot.kind = BrowserKind::Assets;
    snapshot.entries[4].dragged = Some(chair.clone());

    let mut region = region_with(snapshot, &mut atlas);
    let clicked = click(&mut region, &mut atlas, entry_centre(3));

    region.respond(&press(entry_centre(4), KeyModifiers::default(), 1));

    let dragged = region.respond(&moved(point(entry_centre(4).x + 60.0, entry_centre(4).y)));

    assert_eq!(clicked, vec![FileBrowserCommand::Select { index: 3, extend: false, fill: false }]);
    assert!(dragged.commands.iter().any(|command| {
        matches!(command, RegionCommand::StartDrag { payload: DragPayload::Asset(carried), .. } if *carried == chair)
    }));

    Ok(())
}

#[test]
fn header_controls_answer_as_commands() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(files_snapshot(10), &mut atlas);
    let up = centre_of(&mut region, &mut atlas, OperatorId::FILE_PARENT.idname()).ok_or("no Parent button")?;
    let forward = centre_of(&mut region, &mut atlas, OperatorId::FILE_NEXT.idname()).ok_or("no Forward button")?;
    let thumbnails_element = BrowserDisplayMode::ALL.iter().position(|mode| *mode == BrowserDisplayMode::Thumbnails);
    let thumbnails = centre_of_option(&mut region, &mut atlas, "file_browser.display_type", thumbnails_element)
        .ok_or("no Thumbnails")?;
    let filter = centre_of(&mut region, &mut atlas, "file_browser.use_filter").ok_or("no filter toggle")?;
    let home = centre_of(&mut region, &mut atlas, "file.select_bookmark:/Users/someone").ok_or("no Home place")?;
    let bookmark =
        centre_of(&mut region, &mut atlas, OperatorId::FILE_BOOKMARK_ADD.idname()).ok_or("no Add Bookmark")?;
    let size_head = centre_of(&mut region, &mut atlas, "file.sort_column:FILE_SORT_SIZE").ok_or("no Size heading")?;
    let directory = centre_of(&mut region, &mut atlas, "file_browser.directory").ok_or("no directory field")?;

    assert_eq!(click(&mut region, &mut atlas, up), vec![FileBrowserCommand::GoUp]);
    assert!(click(&mut region, &mut atlas, forward).is_empty());
    assert_eq!(
        click(&mut region, &mut atlas, thumbnails),
        vec![FileBrowserCommand::SetDisplayMode(BrowserDisplayMode::Thumbnails)]
    );
    assert_eq!(click(&mut region, &mut atlas, filter), vec![FileBrowserCommand::SetUseFilter(false)]);
    assert_eq!(
        click(&mut region, &mut atlas, home),
        vec![FileBrowserCommand::GoTo { path: "/Users/someone".to_owned() }]
    );
    assert_eq!(click(&mut region, &mut atlas, bookmark), vec![FileBrowserCommand::AddBookmark]);
    assert_eq!(
        click(&mut region, &mut atlas, size_head),
        vec![FileBrowserCommand::SortByColumn(BrowserSortColumn::Size)]
    );

    region.respond(&press(directory, KeyModifiers::default(), 1));
    region.laid_out(&VIEW, &mut atlas);
    region.respond(&release(directory, KeyModifiers::default()));
    region.respond(&RegionEvent::KeyPressed {
        key: "a".to_owned(),
        modifiers: KeyModifiers { command: true, ..KeyModifiers::default() },
    });
    region.respond(&RegionEvent::TextTyped { text: "~/Desktop".to_owned() });

    let committed =
        region.respond(&RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: KeyModifiers::default() });

    assert_eq!(parsed(&committed.commands), vec![FileBrowserCommand::SetDirectory("~/Desktop".to_owned())]);

    Ok(())
}

#[test]
fn thumbnails_are_pictures_in_a_grid_and_arrows_walk() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = files_snapshot(12);

    snapshot.display_mode = BrowserDisplayMode::Thumbnails;

    let mut region = region_with(snapshot, &mut atlas);
    let tile = 96.0 + 24.0;
    let columns = ((VIEW.width_points - PLACES_WIDTH_POINTS - 8.0) / (tile + 8.0)).floor() as usize;
    let second_row = target(&mut region, &mut atlas, &format!("file.entry:{columns}")).ok_or("no second row tile")?;
    let pictures: Vec<(PictureId, f32)> = region
        .laid_out(&VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Picture(mark) => Some((mark.picture, mark.rect.width)),
            _ => None,
        })
        .collect();
    let walked = region.respond(&RegionEvent::KeyPressed {
        key: "down".to_owned(),
        modifiers: KeyModifiers { shift: true, ..KeyModifiers::default() },
    });

    assert_eq!(
        (second_row.rect.x, second_row.rect.y),
        (PLACES_WIDTH_POINTS + 8.0, BARS_POINTS + 8.0 + 96.0 + 24.0 + 20.0 + 8.0)
    );
    assert_eq!(pictures.len(), 9);
    assert!(pictures.iter().all(|(picture, width)| picture.0 >= 3 && *width == 96.0));
    assert_eq!(
        parsed(&walked.commands),
        vec![FileBrowserCommand::Walk(BrowserWalk {
            direction: BrowserWalkDirection::Down,
            columns,
            rows_are_columns: false,
            extend: true,
            fill: false,
        })]
    );

    Ok(())
}

#[test]
fn the_asset_browser_draws_a_disabled_place_row_and_its_arrival_note() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = FileBrowserSnapshot {
        kind: BrowserKind::Assets,
        shows_places: true,
        shows_path_bar: true,
        places: vec![BrowserPlaceSection {
            title: "Catalogs".to_owned(),
            places: vec![
                BrowserPlace {
                    title: "All".to_owned(),
                    icon: "ASSET_MANAGER".to_owned(),
                    path: "all".to_owned(),
                    current: true,
                    enabled: true,
                    depth: 0,
                },
                BrowserPlace {
                    title: "Unassigned".to_owned(),
                    icon: "FILE_HIDDEN".to_owned(),
                    path: "unassigned".to_owned(),
                    current: false,
                    enabled: false,
                    depth: 0,
                },
            ],
            adds_bookmark: false,
        }],
        unavailable_note: Some("Asset libraries arrive with #156.".to_owned()),
        ..FileBrowserSnapshot::default()
    };
    let mut region = region_with(snapshot, &mut atlas);
    let search = target(&mut region, &mut atlas, "file_browser.filter_search").ok_or("no search field")?;
    let unassigned = target(&mut region, &mut atlas, "file.select_bookmark:unassigned").ok_or("no Unassigned")?;
    let shows_note = region
        .laid_out(&VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .any(|drawn| matches!(drawn, DrawItem::Text(run) if run.text == "Asset libraries arrive with #156."));
    let pressed_list = region.respond(&press(point(500.0, 300.0), KeyModifiers::default(), 2));

    assert!(!search.enabled);
    assert!(!unassigned.enabled);
    assert!(shows_note);
    assert!(pressed_list.commands.is_empty());

    Ok(())
}

#[test]
fn ten_thousand_entries_lay_out_within_budget() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(files_snapshot(10_000), &mut atlas);
    let in_list = point(500.0, 300.0);

    let mut timings_milliseconds: Vec<f64> = (0..21)
        .map(|attempt| {
            let delta = if attempt % 2 == 0 { -20.0 } else { 20.0 };

            region.respond(&RegionEvent::Scrolled { point: in_list, delta_x_points: 0.0, delta_y_points: delta });

            let started = Instant::now();

            region.laid_out(&VIEW, &mut atlas);

            started.elapsed().as_secs_f64() * 1000.0
        })
        .collect();

    timings_milliseconds.sort_by(f64::total_cmp);

    let median_milliseconds = timings_milliseconds[timings_milliseconds.len() / 2];

    println!("10,000-entry file list laid out in {median_milliseconds:.3} ms (median of 21)");
    assert!(median_milliseconds < LAYOUT_BUDGET_MILLISECONDS);

    Ok(())
}

#[test]
fn commands_round_trip_through_their_ids() {
    let commands: Vec<RegionCommand> = [
        "file.select_extend_fill:7",
        "file.select_box_subtract:1,4",
        "file.select_box_set:",
        "file.select_walk:left:5:1:0:0",
        "file.select_bookmark:/Volumes/Drive: Two",
    ]
    .into_iter()
    .filter_map(PressedOperation::parsed)
    .map(|operation| RegionCommand::RunOperator { operation })
    .collect();

    assert_eq!(
        parsed(&commands),
        vec![
            FileBrowserCommand::Select { index: 7, extend: true, fill: true },
            FileBrowserCommand::BoxSelect { indices: BTreeSet::from([1, 4]), mode: BrowserBoxMode::Subtract },
            FileBrowserCommand::BoxSelect { indices: BTreeSet::new(), mode: BrowserBoxMode::Set },
            FileBrowserCommand::Walk(BrowserWalk {
                direction: BrowserWalkDirection::Left,
                columns: 5,
                rows_are_columns: true,
                extend: false,
                fill: false,
            }),
            FileBrowserCommand::GoTo { path: "/Volumes/Drive: Two".to_owned() },
        ]
    );
    assert_eq!(PressedOperation::parsed("file.select_sideways:1"), None);
}

#[test]
fn t_toggles_the_source_list_and_its_absence_gives_the_list_the_full_width() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(files_snapshot(3), &mut atlas);
    let key_t = RegionEvent::KeyPressed { key: "t".to_owned(), modifiers: KeyModifiers::default() };

    assert_eq!(parsed(&region.respond(&key_t).commands), vec![FileBrowserCommand::SetShowsPlaces(false)]);

    region.adopt(FileBrowserSnapshot { shows_places: false, ..files_snapshot(3) });

    let first_entry = target(&mut region, &mut atlas, "file.entry:0").ok_or("no first entry")?;

    assert_eq!((first_entry.rect.x, first_entry.rect.width), (0.0, VIEW.width_points));
    assert_eq!(parsed(&region.respond(&key_t).commands), vec![FileBrowserCommand::SetShowsPlaces(true)]);

    Ok(())
}

fn drawn_icons(region: &mut FileBrowserRegion, atlas: &mut GlyphAtlas, view: &RegionView) -> Vec<(String, f32, f32)> {
    region
        .laid_out(view, atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) => Some((mark.icon.clone(), mark.rect.width, mark.tint.alpha)),
            _ => None,
        })
        .collect()
}

#[test]
fn folders_without_pictures_draw_the_large_folder_with_their_place_mark() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = files_snapshot(3);

    snapshot.display_mode = BrowserDisplayMode::Thumbnails;
    snapshot.places[0].places.push(BrowserPlace {
        title: "Desktop".to_owned(),
        icon: "DESKTOP".to_owned(),
        path: "/Users/someone/Work/item 0".to_owned(),
        current: false,
        enabled: true,
        depth: 0,
    });

    let mut region = region_with(snapshot, &mut atlas);
    let icons = drawn_icons(&mut region, &mut atlas, &VIEW);
    let large_folders: Vec<(f32, f32)> = icons
        .iter()
        .filter(|(icon, _, _)| icon == "FILE_FOLDER_LARGE")
        .map(|(_, width, alpha)| (*width, (*alpha * 10.0).round() / 10.0))
        .collect();
    let marks: Vec<f32> = icons
        .iter()
        .filter(|(icon, width, _)| icon == "DESKTOP" && *width > 16.0)
        .map(|(_, width, _)| *width)
        .collect();

    assert_eq!(large_folders, vec![(96.0, 1.0), (96.0, 1.0), (96.0, 0.3)]);
    assert_eq!(marks, vec![36.0]);
    assert!(!icons.iter().any(|(icon, _, _)| icon == "FILE_FOLDER"));

    Ok(())
}

#[test]
fn a_narrow_path_bar_wraps_its_filters_onto_a_second_row() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let narrow = RegionView { width_points: 200.0, height_points: 400.0, scroll_y_points: 0.0 };
    let mut region = FileBrowserRegion::new();

    region.adopt(files_snapshot(3));

    let hits = region.laid_out(&narrow, &mut atlas).hits.targets.clone();
    let rect_of =
        |control_id: &str| hits.iter().find(|target| target.control_id == control_id).map(|target| target.rect);
    let directory = rect_of("file_browser.directory").ok_or("no directory field")?;
    let search = rect_of("file_browser.filter_search").ok_or("no search field")?;
    let back = rect_of(OperatorId::FILE_PREVIOUS.idname()).ok_or("no Back button")?;
    let heading = rect_of("file.sort_column:FILE_SORT_ALPHA").ok_or("no Name heading")?;

    assert_eq!((back.y, back.height), (26.0 + 4.0, 26.0));
    assert_eq!(directory.y, back.y);
    assert_eq!(search.y, back.y + 28.0);
    assert_eq!(heading.y, 26.0 + 62.0);

    Ok(())
}

#[test]
fn the_area_header_opens_the_editor_type_and_the_browser_menus() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(files_snapshot(3), &mut atlas);
    let header: Vec<(String, f32)> = region
        .laid_out(&VIEW, &mut atlas)
        .hits
        .targets
        .iter()
        .filter(|target| target.rect.max_y() <= 26.0)
        .map(|target| (target.control_id.clone(), target.rect.x))
        .collect();
    let view = centre_of(&mut region, &mut atlas, "menu.FILEBROWSER_MT_view").ok_or("no View menu")?;

    region.respond(&moved(view));
    region.laid_out(&VIEW, &mut atlas);

    let mut commands = region.respond(&press(view, KeyModifiers::default(), 1)).commands;

    region.laid_out(&VIEW, &mut atlas);
    commands.extend(region.respond(&release(view, KeyModifiers::default())).commands);

    let names: Vec<&str> = header.iter().map(|(control_id, _)| control_id.as_str()).collect();

    assert_eq!(names, vec!["menu.editor_type", "menu.FILEBROWSER_MT_view", "menu.FILEBROWSER_MT_select"]);
    assert!(commands.iter().any(|command| matches!(
        command,
        RegionCommand::OpenRecordedMenu { menu, .. } if menu == "FILEBROWSER_MT_view"
    )));

    Ok(())
}

fn area_header_targets(region: &mut FileBrowserRegion, atlas: &mut GlyphAtlas) -> Vec<HitTarget> {
    region.laid_out(&VIEW, atlas).hits.targets.iter().filter(|target| target.rect.max_y() <= 26.0).cloned().collect()
}

#[test]
fn the_area_header_names_its_controls_and_draws_them_the_same_way_twice() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(files_snapshot(3), &mut atlas);
    let first = area_header_targets(&mut region, &mut atlas);

    region.adopt(files_snapshot(9));

    let again = area_header_targets(&mut region, &mut atlas);
    let named: Vec<(&str, Option<&str>, WidgetKind)> =
        first.iter().map(|target| (target.control_id.as_str(), target.tooltip.as_deref(), target.kind)).collect();

    assert_eq!(
        named,
        vec![
            ("menu.editor_type", Some("Editor Type: current editor type for this area"), WidgetKind::Menu),
            ("menu.FILEBROWSER_MT_view", Some("View"), WidgetKind::Menu),
            ("menu.FILEBROWSER_MT_select", Some("Select"), WidgetKind::Menu),
        ]
    );
    assert_eq!(first[0].rect.height, 20.0);
    assert!(first[1].rect.x > first[0].rect.max_x(), "the View menu overlaps the editor type");
    assert_eq!(
        first.iter().map(|target| (target.control_id.clone(), target.rect)).collect::<Vec<(String, PointRect)>>(),
        again.iter().map(|target| (target.control_id.clone(), target.rect)).collect::<Vec<(String, PointRect)>>()
    );

    Ok(())
}

#[test]
fn the_asset_browser_area_header_adds_its_catalog_menu() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region =
        region_with(FileBrowserSnapshot { kind: BrowserKind::Assets, ..FileBrowserSnapshot::default() }, &mut atlas);
    let named: Vec<String> =
        area_header_targets(&mut region, &mut atlas).iter().map(|target| target.control_id.clone()).collect();
    let catalog = centre_of(&mut region, &mut atlas, "menu.ASSETBROWSER_MT_catalog").ok_or("no Catalog menu")?;
    let mut opened = region.respond(&press(catalog, KeyModifiers::default(), 1)).commands;

    region.laid_out(&VIEW, &mut atlas);
    opened.extend(region.respond(&release(catalog, KeyModifiers::default())).commands);

    assert_eq!(
        named,
        vec![
            "menu.editor_type".to_owned(),
            "menu.ASSETBROWSER_MT_view".to_owned(),
            "menu.ASSETBROWSER_MT_select".to_owned(),
            "menu.ASSETBROWSER_MT_catalog".to_owned(),
        ]
    );
    assert!(opened.iter().any(|command| matches!(
        command,
        RegionCommand::OpenRecordedMenu { menu, .. } if menu == "ASSETBROWSER_MT_catalog"
    )));

    Ok(())
}

#[test]
fn the_header_popovers_draw_the_reference_s_chevron_pair_and_no_disclosure_icon() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(files_snapshot(3), &mut atlas);
    let display = target(&mut region, &mut atlas, "file_browser.open_popup:file_browser.display_settings")
        .ok_or("no display settings popover")?;
    let filter = target(&mut region, &mut atlas, "file_browser.open_popup:file_browser.filter_settings")
        .ok_or("no filter settings popover")?;
    let laid_out = region.laid_out(&VIEW, &mut atlas);
    let disclosures = laid_out
        .draw
        .items
        .iter()
        .filter(|drawn| matches!(drawn, DrawItem::Icon(mark) if mark.icon == "DOWNARROW_HLT"))
        .count();
    let pairs_in = |rect: PointRect| {
        laid_out
            .draw
            .items
            .iter()
            .filter(|drawn| match drawn {
                DrawItem::MenuChevron(chevron) => chevron.button == rect,
                _ => false,
            })
            .count()
    };

    assert_eq!(disclosures, 0);
    assert_eq!((pairs_in(display.rect), pairs_in(filter.rect)), (1, 1));

    Ok(())
}

#[test]
fn recorded_file_browser_and_color_space_menus_have_their_reference_rows() -> TestOutcome {
    let operations = recorded_menu("FILEBROWSER_MT_operations_menu").ok_or("FILEBROWSER_MT_operations_menu missing")?;
    let view_pie = recorded_menu("FILEBROWSER_MT_view_pie").ok_or("FILEBROWSER_MT_view_pie missing")?;
    let color_space = recorded_menu("UI_MT_color_space_select").ok_or("UI_MT_color_space_select missing")?;

    assert!(operations.rows.iter().any(|row| row.key == "file.external_operation.folder_open"));
    assert!(operations.rows.iter().any(|row| row.key == "file.external_operation.properties"));
    assert_eq!(
        view_pie.rows.iter().map(|row| row.title.as_str()).collect::<Vec<&str>>(),
        vec!["Vertical List", "Horizontal List", "Thumbnails"]
    );
    assert!(color_space.rows.iter().any(|row| row.title == "sRGB"));
    assert!(color_space.rows.iter().any(|row| row.title == "Linear Rec.709"));

    Ok(())
}

#[test]
fn frame_selected_shows_the_first_selected_entry_and_as_much_of_the_rest_as_fits() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = files_snapshot(200);

    snapshot.active = Some(65);
    for (index, entry) in snapshot.entries.iter_mut().enumerate() {
        entry.selected = index == 60 || index == 70;
    }

    let mut region = region_with(snapshot, &mut atlas);

    assert!(region.frame_selected());

    let scrolled = region.entries_scroll_points();
    let shown_height = VIEW.height_points - ENTRIES_TOP;

    assert!(scrolled <= 60.0 * ROW_POINTS, "the first selected entry is in view at {scrolled}");
    assert!(scrolled + shown_height >= 71.0 * ROW_POINTS, "the last selected entry is in view at {scrolled}");

    let mut spread = files_snapshot(200);

    spread.active = None;
    for (index, entry) in spread.entries.iter_mut().enumerate() {
        entry.selected = index == 10 || index == 190;
    }

    let mut region = region_with(spread, &mut atlas);

    assert!(region.frame_selected());
    assert_eq!(region.entries_scroll_points(), 10.0 * ROW_POINTS, "the first entry wins when both cannot fit");

    Ok(())
}

#[test]
fn frame_selected_without_a_selection_or_an_active_entry_moves_nothing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = files_snapshot(200);

    snapshot.active = None;
    for entry in &mut snapshot.entries {
        entry.selected = false;
    }

    let mut region = region_with(snapshot, &mut atlas);

    assert!(!region.frame_selected());
    assert_eq!(region.entries_scroll_points(), 0.0);

    Ok(())
}
