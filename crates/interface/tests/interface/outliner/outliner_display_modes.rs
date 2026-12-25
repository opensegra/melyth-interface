use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use std::time::Instant;

use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{
    KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply,
};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::outliner::outliner_operator::{BoxSelectMode, OutlinerOperator};
use melyth_interface::outliner::outliner_region::OutlinerRegion;
use melyth_interface::outliner::outliner_snapshot::{
    FilterEntry, FilterEntryControl, OutlinerDisplayShown, OutlinerHeaderShown, OutlinerMessage, OutlinerRowKind,
    OutlinerSnapshot, RestrictionColumns, RowUsers, ShownOutlinerRow,
};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WIDTH_POINTS: f32 = 320.0;
const HEIGHT_POINTS: f32 = 420.0;
const HEADER_POINTS: f32 = 26.0;
const USERS_COLUMN_POINTS: f32 = 24.0;
const SCROLL_BAR_POINTS: f32 = 11.0;
const FILE_LAYOUT_BUDGET_MILLISECONDS: f64 = 1.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn view() -> RegionView {
    RegionView { width_points: WIDTH_POINTS, height_points: HEIGHT_POINTS, scroll_y_points: 0.0 }
}

fn row_centre(index: usize, x: f32) -> RegionPoint {
    RegionPoint { x, y: HEADER_POINTS + 1.0 + 20.0 * index as f32 + 10.0 }
}

fn press(point: RegionPoint, modifiers: KeyModifiers, clicks: u8) -> RegionEvent {
    RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, clicks }
}

fn release(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers: KeyModifiers::default() }
}

fn moved(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() }
}

fn key(name: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers: KeyModifiers::default() }
}

fn operator_ids(reply: &RegionReply) -> Vec<String> {
    reply
        .commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => Some(operation.control_id()),
            _ => None,
        })
        .collect()
}

fn texts_of(region: &mut OutlinerRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    region
        .laid_out(&view(), atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect()
}

fn named_row(id: &str, name: &str, depth: u32, kind: OutlinerRowKind) -> ShownOutlinerRow {
    ShownOutlinerRow {
        id: id.to_owned(),
        name: name.to_owned(),
        icon: "DOT".to_owned(),
        depth,
        kind,
        ..Default::default()
    }
}

fn displays() -> Vec<OutlinerDisplayShown> {
    [
        ("scenes", "Scenes", None),
        ("viewLayer", "View Layer", None),
        ("videoSequencer", "Video Sequencer", Some("#159")),
        ("blenderFile", "Melyth File", None),
        ("dataAPI", "Data API", None),
        ("libraryOverrides", "Library Overrides", None),
        ("unusedData", "Unused Data", None),
    ]
    .into_iter()
    .map(|(id, title, arrives)| OutlinerDisplayShown {
        id: id.to_owned(),
        title: title.to_owned(),
        icon: "DOT".to_owned(),
        arrives: arrives.map(str::to_owned),
    })
    .collect()
}

fn default_scene_snapshot() -> OutlinerSnapshot {
    let mut scene_collection = named_row("scene", "Scene Collection", 0, OutlinerRowKind::SceneCollection);
    let mut collection = named_row("scene/collection.1", "Collection", 1, OutlinerRowKind::Collection);
    let objects = [("2", "Camera"), ("3", "Cube"), ("4", "Light")].map(|(id, name)| {
        let mut object = named_row(&format!("scene/collection.1/object.{id}"), name, 2, OutlinerRowKind::Object);

        object.has_children = true;
        object.renamable = true;

        object
    });

    scene_collection.has_children = true;
    scene_collection.expanded = true;
    collection.has_children = true;
    collection.expanded = true;
    collection.renamable = true;

    OutlinerSnapshot {
        displays: displays(),
        header: OutlinerHeaderShown {
            shows_search: true,
            shows_filter_popover: true,
            shows_new_collection: true,
            ..OutlinerHeaderShown::default()
        },
        filter_entries: vec![
            FilterEntry {
                key: "heading.Filter".to_owned(),
                label: "Filter".to_owned(),
                control: FilterEntryControl::Heading,
                enabled: true,
                tooltip: None,
                operator: None,
            },
            FilterEntry {
                key: "showsObjects".to_owned(),
                label: "Objects".to_owned(),
                control: FilterEntryControl::Toggle { on: true },
                enabled: true,
                tooltip: None,
                operator: None,
            },
        ],
        rows: [vec![scene_collection, collection], objects.to_vec()].concat().into(),
        ..OutlinerSnapshot::default()
    }
}

fn expanded_cube(snapshot: &OutlinerSnapshot) -> OutlinerSnapshot {
    let mut expanded = snapshot.clone();

    expanded.rows[3].expanded = true;
    expanded
        .rows
        .insert(4, named_row("scene/collection.1/object.3/contents.3", "Cube", 3, OutlinerRowKind::ObjectData));

    expanded
}

fn file_snapshot(block_count: usize) -> OutlinerSnapshot {
    let mut rows = vec![ShownOutlinerRow {
        has_children: true,
        expanded: true,
        ..named_row("file", "Current File", 0, OutlinerRowKind::FileRoot)
    }];

    rows.push(ShownOutlinerRow {
        has_children: true,
        expanded: true,
        ..named_row("file/group.meshes", "Meshes", 1, OutlinerRowKind::DataBlockGroup)
    });
    rows.extend((0..block_count).map(|index| ShownOutlinerRow {
        users: Some(RowUsers { shown_users: index % 3, fake_user: Some(index % 2 == 0), orphan: index % 3 == 0 }),
        renamable: true,
        ..named_row(
            &format!("file/group.meshes/block.meshes.{index}"),
            &format!("Mesh.{index:04}"),
            2,
            OutlinerRowKind::DataBlock,
        )
    }));

    OutlinerSnapshot {
        display: OutlinerDisplayShown {
            id: "blenderFile".to_owned(),
            title: "Melyth File".to_owned(),
            icon: "FILE_BLEND".to_owned(),
            arrives: None,
        },
        displays: displays(),
        header: OutlinerHeaderShown {
            shows_search: true,
            shows_type_filter: true,
            type_kind: Some(ChoiceOption {
                identifier: "meshes".to_owned(),
                label: "Meshes".to_owned(),
                icon: None,
                tooltip: None,
                arrives: None,
            }),
            type_choices: vec![ChoiceOption {
                identifier: "meshes".to_owned(),
                label: "Meshes".to_owned(),
                icon: None,
                tooltip: None,
                arrives: None,
            }],
            ..OutlinerHeaderShown::default()
        },
        rows: rows.into(),
        columns: RestrictionColumns { shows_users: true, ..RestrictionColumns::none() },
        ..OutlinerSnapshot::default()
    }
}

fn region_showing(snapshot: OutlinerSnapshot) -> Result<(OutlinerRegion, GlyphAtlas), Box<dyn std::error::Error>> {
    let mut atlas = load_system_atlas()?;
    let mut region = OutlinerRegion::new();

    region.adopt(snapshot);
    region.laid_out(&view(), &mut atlas);

    Ok((region, atlas))
}

#[test]
fn the_default_scene_shows_every_row_and_opens_an_object() -> TestOutcome {
    let snapshot = default_scene_snapshot();
    let (mut region, mut atlas) = region_showing(snapshot.clone())?;

    let texts = texts_of(&mut region, &mut atlas);

    for name in ["Scene Collection", "Collection", "Camera", "Cube", "Light"] {
        assert!(texts.iter().any(|text| text == name), "{name} is drawn");
    }

    let opened = region.respond(&press(row_centre(3, 30.0), KeyModifiers::default(), 1));

    assert_eq!(operator_ids(&opened), vec!["outliner.item_openclose:scene/collection.1/object.3".to_owned()]);
    assert_eq!(region.opened_rows().get("scene/collection.1/object.3"), Some(&true));

    region.respond(&release(row_centre(3, 30.0)));
    region.adopt(expanded_cube(&snapshot));

    let texts = texts_of(&mut region, &mut atlas);

    assert_eq!(texts.iter().filter(|text| text.as_str() == "Cube").count(), 2);
    assert!(texts.iter().any(|text| text == "Light"));

    Ok(())
}

#[test]
fn the_display_menu_lists_every_mode_and_switches_the_view() -> TestOutcome {
    let (mut region, _atlas) = region_showing(default_scene_snapshot())?;

    let opened = region.respond(&press(RegionPoint { x: 66.0, y: 12.0 }, KeyModifiers::default(), 1));
    let menu = opened.commands.iter().find_map(|command| match command {
        RegionCommand::OpenMenu { control_id, options, .. } if control_id == "display_mode" => Some(options.clone()),
        _ => None,
    });
    let Some(options) = menu else { return Err("the display menu opens".into()) };

    assert_eq!(options.len(), 7);
    assert!(options.iter().any(|option| option.label == "Video Sequencer — #159"));

    let chosen = region.respond(&RegionEvent::MenuChosen {
        control_id: "display_mode".to_owned(),
        choice: MenuChoice::Value("blenderFile".to_owned()),
    });

    assert_eq!(region.view_state().display, "blenderFile");
    assert_eq!(operator_ids(&chosen), vec!["outliner.view_refresh".to_owned()]);

    Ok(())
}

#[test]
fn an_unbuilt_display_shows_its_arrival() -> TestOutcome {
    let snapshot = OutlinerSnapshot {
        display: OutlinerDisplayShown {
            id: "videoSequencer".to_owned(),
            title: "Video Sequencer".to_owned(),
            icon: "SEQUENCE".to_owned(),
            arrives: Some("#159".to_owned()),
        },
        displays: displays(),
        ..OutlinerSnapshot::default()
    };
    let (mut region, mut atlas) = region_showing(snapshot)?;

    assert!(texts_of(&mut region, &mut atlas).iter().any(|text| text.contains("arrives in #159")));

    Ok(())
}

#[test]
fn typing_in_search_narrows_the_view_and_escape_clears_it() -> TestOutcome {
    let (mut region, _atlas) = region_showing(default_scene_snapshot())?;

    let focused = region.respond(&press(RegionPoint { x: 100.0, y: 12.0 }, KeyModifiers::default(), 1));
    let typed = region.respond(&RegionEvent::TextTyped { text: "Cu".to_owned() });

    assert!(focused.commands.contains(&RegionCommand::StartTextEditing { control_id: "search".to_owned() }));
    assert_eq!(region.view_state().search_text, "Cu");
    assert_eq!(operator_ids(&typed), vec!["outliner.view_refresh".to_owned()]);

    let cleared = region.respond(&key("escape"));

    assert_eq!(region.view_state().search_text, "");
    assert!(cleared.commands.contains(&RegionCommand::EndTextEditing));

    Ok(())
}

#[test]
fn the_filter_popover_toggles_a_filter() -> TestOutcome {
    let (mut region, mut atlas) = region_showing(default_scene_snapshot())?;
    let filter_x = WIDTH_POINTS - 6.0 - 20.0 - 6.0 - 15.0;

    region.respond(&press(RegionPoint { x: filter_x, y: 12.0 }, KeyModifiers::default(), 1));

    let texts = texts_of(&mut region, &mut atlas);

    assert!(texts.iter().any(|text| text == "Objects"));

    let popover_entry = RegionPoint { x: WIDTH_POINTS - 100.0, y: HEADER_POINTS + 2.0 + 4.0 + 20.0 + 10.0 };
    let toggled = region.respond(&press(popover_entry, KeyModifiers::default(), 1));

    assert_eq!(region.view_state().filter_flags.get("showsObjects"), Some(&false));
    assert_eq!(operator_ids(&toggled), vec!["outliner.view_refresh".to_owned()]);

    Ok(())
}

#[test]
fn double_clicking_a_name_renames_it_in_place() -> TestOutcome {
    let (mut region, _atlas) = region_showing(default_scene_snapshot())?;

    let started = region.respond(&press(row_centre(3, 80.0), KeyModifiers::default(), 2));

    region.respond(&key("delete"));
    region.respond(&RegionEvent::TextTyped { text: "Box".to_owned() });

    let committed = region.respond(&key("return"));

    assert!(started.commands.contains(&RegionCommand::StartTextEditing { control_id: "rename".to_owned() }));
    assert_eq!(operator_ids(&committed), vec!["outliner.item_rename:scene/collection.1/object.3=Box".to_owned()]);
    assert!(committed.commands.contains(&RegionCommand::EndTextEditing));

    Ok(())
}

#[test]
fn a_double_click_renames_only_over_the_name_and_only_without_a_modifier() -> TestOutcome {
    let (mut region, _atlas) = region_showing(default_scene_snapshot())?;
    let control = KeyModifiers { control: true, ..KeyModifiers::default() };
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };
    let presses = [
        (row_centre(3, 250.0), KeyModifiers::default(), false, false),
        (row_centre(3, 80.0), control, true, false),
        (row_centre(3, 80.0), shift, false, true),
    ];

    for (point, modifiers, extend, range) in presses {
        let reply = region.respond(&press(point, modifiers, 2));
        let activated = operator_ids(&reply).first().and_then(|id| OutlinerOperator::parse(id));

        assert!(
            !reply.commands.contains(&RegionCommand::StartTextEditing { control_id: "rename".to_owned() }),
            "a double click at {point:?} with {modifiers:?} is item_activate's recursive row, not item_rename's"
        );
        let Some(OutlinerOperator::Activate { row, flags }) = activated else {
            return Err(format!("a double click at {point:?} activates the row: {reply:?}").into());
        };

        assert_eq!(row, "scene/collection.1/object.3");
        assert!(flags.recursive && flags.extend == extend && flags.range == range, "{flags:?}");
    }

    Ok(())
}

#[test]
fn dragging_an_object_onto_a_collection_drops_it_there() -> TestOutcome {
    let (mut region, _atlas) = region_showing(default_scene_snapshot())?;

    region.respond(&press(row_centre(4, 120.0), KeyModifiers::default(), 1));
    region.respond(&moved(row_centre(3, 120.0)));
    region.respond(&moved(row_centre(1, 120.0)));

    let dropped = region.respond(&release(row_centre(1, 120.0)));
    let Some(OutlinerOperator::Drop { dragged, over, fraction_permille, .. }) =
        operator_ids(&dropped).first().and_then(|id| OutlinerOperator::parse(id))
    else {
        return Err("a drop is sent".into());
    };

    assert_eq!(dragged, "scene/collection.1/object.4");
    assert_eq!(over.as_deref(), Some("scene/collection.1"));
    assert_eq!(fraction_permille, 500);

    Ok(())
}

#[test]
fn a_box_dragged_from_empty_space_selects_the_rows_it_crosses() -> TestOutcome {
    let (mut region, _atlas) = region_showing(default_scene_snapshot())?;
    let below = RegionPoint { x: 100.0, y: HEADER_POINTS + 1.0 + 20.0 * 7.0 };

    region.respond(&press(below, KeyModifiers::default(), 1));
    region.respond(&moved(row_centre(3, 140.0)));

    let selected = region.respond(&release(row_centre(3, 140.0)));
    let Some(OutlinerOperator::SelectBox { mode, rows }) =
        operator_ids(&selected).first().and_then(|id| OutlinerOperator::parse(id))
    else {
        return Err("a box selection is sent".into());
    };

    assert_eq!(mode, BoxSelectMode::Set);
    assert_eq!(rows, vec!["scene/collection.1/object.3".to_owned(), "scene/collection.1/object.4".to_owned()]);

    Ok(())
}

#[test]
fn the_file_display_lists_users_and_toggles_fake_users() -> TestOutcome {
    let (mut region, mut atlas) = region_showing(file_snapshot(4))?;
    let texts = texts_of(&mut region, &mut atlas);

    assert!(texts.iter().any(|text| text == "Current File"));
    assert!(texts.iter().any(|text| text == "Mesh.0002"));

    let shield_x = WIDTH_POINTS - USERS_COLUMN_POINTS - SCROLL_BAR_POINTS + 10.0;
    let toggled = region.respond(&press(row_centre(2, shield_x), KeyModifiers::default(), 1));

    assert_eq!(operator_ids(&toggled), vec!["outliner.id_fake_user:file/group.meshes/block.meshes.0".to_owned()]);

    Ok(())
}

#[test]
fn unused_data_without_blocks_says_so() -> TestOutcome {
    let snapshot = OutlinerSnapshot {
        display: OutlinerDisplayShown {
            id: "unusedData".to_owned(),
            title: "Unused Data".to_owned(),
            icon: "ORPHAN_DATA".to_owned(),
            arrives: None,
        },
        header: OutlinerHeaderShown { shows_search: true, shows_purge: true, ..OutlinerHeaderShown::default() },
        message: Some(OutlinerMessage {
            title: "No Unused Data".to_owned(),
            detail: "Every data-block has a user or a fake user.".to_owned(),
        }),
        ..OutlinerSnapshot::default()
    };
    let (mut region, mut atlas) = region_showing(snapshot)?;
    let texts = texts_of(&mut region, &mut atlas);

    assert!(texts.iter().any(|text| text == "No Unused Data"));
    assert!(texts.iter().any(|text| text == "Purge"));

    let purge = region.respond(&press(RegionPoint { x: WIDTH_POINTS - 30.0, y: 12.0 }, KeyModifiers::default(), 1));

    assert_eq!(operator_ids(&purge), vec![OperatorId::OUTLINER_ORPHANS_PURGE.idname().to_owned()]);

    Ok(())
}

#[test]
fn a_five_thousand_row_file_lays_out_within_a_millisecond() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = file_snapshot(5_000);
    let mut region = OutlinerRegion::new();

    region.adopt(snapshot.clone());
    region.laid_out(&view(), &mut atlas);
    region.respond(&RegionEvent::Scrolled {
        point: row_centre(1, 50.0),
        delta_x_points: 0.0,
        delta_y_points: -40_000.0,
    });

    let mut timings_milliseconds: Vec<f64> = (0..21)
        .map(|attempt| {
            let delta_y_points = if attempt % 2 == 0 { 20.0 } else { -20.0 };

            region.respond(&RegionEvent::Scrolled { point: row_centre(1, 50.0), delta_x_points: 0.0, delta_y_points });

            let started = Instant::now();
            let text_runs = region
                .laid_out(&view(), &mut atlas)
                .draw
                .items
                .iter()
                .filter(|drawn| matches!(drawn, DrawItem::Text(_)))
                .count();
            let elapsed = started.elapsed().as_secs_f64() * 1000.0;

            assert!(text_runs < 80, "only the visible rows are laid out, {text_runs} text runs");

            elapsed
        })
        .collect();

    timings_milliseconds.sort_by(f64::total_cmp);

    let median_milliseconds = timings_milliseconds[timings_milliseconds.len() / 2];

    println!("5,000-row file display: median layout {median_milliseconds:.3} ms");
    assert!(
        median_milliseconds < FILE_LAYOUT_BUDGET_MILLISECONDS,
        "5,000 rows took {median_milliseconds:.3} ms, budget {FILE_LAYOUT_BUDGET_MILLISECONDS} ms"
    );

    Ok(())
}

#[test]
fn the_header_starts_with_an_editor_type_button_like_every_area() -> TestOutcome {
    let (mut region, _atlas) = region_showing(default_scene_snapshot())?;
    let pressed = region.respond(&press(RegionPoint { x: 20.0, y: 12.0 }, KeyModifiers::default(), 1));

    assert!(
        pressed
            .commands
            .iter()
            .any(|command| matches!(command, RegionCommand::RunOperator { operation } if operation.control_id() == "menu.editor_type")),
        "{:?}",
        pressed.commands
    );

    Ok(())
}
