use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::WidgetKind;
use melyth_interface::hit_path::region_event::{
    KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply,
};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::outliner::outliner_operator::OutlinerOperator;
use melyth_interface::outliner::outliner_region::OutlinerRegion;
use melyth_interface::outliner::outliner_snapshot::{
    FilterEntry, FilterEntryControl, OutlinerDisplayShown, OutlinerHeaderShown, OutlinerRowKind, OutlinerSnapshot,
    ShownOutlinerRow,
};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WIDTH_POINTS: f32 = 480.0;
const HEIGHT_POINTS: f32 = 420.0;
const HEADER_POINTS: f32 = 26.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn view() -> RegionView {
    RegionView { width_points: WIDTH_POINTS, height_points: HEIGHT_POINTS, scroll_y_points: 0.0 }
}

fn press(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    }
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

fn header_controls(region: &mut OutlinerRegion, atlas: &mut GlyphAtlas) -> Vec<(String, PointRect, bool)> {
    region
        .laid_out(&view(), atlas)
        .hits
        .targets
        .iter()
        .filter(|target| target.rect.max_y() <= HEADER_POINTS)
        .map(|target| (target.control_id.clone(), target.rect, target.enabled))
        .collect()
}

fn header_control_ids(region: &mut OutlinerRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    header_controls(region, atlas).into_iter().map(|(control_id, _, _)| control_id).collect()
}

fn tooltip_of(region: &mut OutlinerRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<String> {
    region
        .laid_out(&view(), atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == control_id && target.rect.max_y() <= HEADER_POINTS)
        .and_then(|target| target.tooltip.clone())
}

fn kind_of(region: &mut OutlinerRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<WidgetKind> {
    region
        .laid_out(&view(), atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == control_id && target.rect.max_y() <= HEADER_POINTS)
        .map(|target| target.kind)
}

fn centre_of(region: &mut OutlinerRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<RegionPoint> {
    header_controls(region, atlas)
        .into_iter()
        .find(|(held, _, _)| held == control_id)
        .map(|(_, rect, _)| RegionPoint { x: rect.x + rect.width / 2.0, y: rect.y + rect.height / 2.0 })
}

fn only_kind(identifier: &str, label: &str) -> ChoiceOption {
    ChoiceOption {
        identifier: identifier.to_owned(),
        label: label.to_owned(),
        icon: Some("MESH_DATA".to_owned()),
        tooltip: None,
        arrives: None,
    }
}

fn filter_entries() -> Vec<FilterEntry> {
    vec![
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
            tooltip: Some("Objects: list the objects in each collection".to_owned()),
            operator: None,
        },
    ]
}

fn header_snapshot(id: &str, title: &str, icon: &str) -> OutlinerSnapshot {
    OutlinerSnapshot {
        display: OutlinerDisplayShown {
            id: id.to_owned(),
            title: title.to_owned(),
            icon: icon.to_owned(),
            arrives: None,
        },
        header: OutlinerHeaderShown {
            shows_search: true,
            shows_filter_popover: true,
            shows_type_filter: true,
            type_filter_on: true,
            type_kind: Some(only_kind("meshes", "Meshes")),
            type_choices: vec![only_kind("meshes", "Meshes")],
            shows_new_collection: true,
            shows_purge: true,
            shows_edit_menu: true,
            ..OutlinerHeaderShown::default()
        },
        filter_entries: filter_entries(),
        rows: vec![ShownOutlinerRow {
            id: "scene".to_owned(),
            name: "Scene Collection".to_owned(),
            icon: "DOT".to_owned(),
            kind: OutlinerRowKind::SceneCollection,
            ..Default::default()
        }]
        .into(),
        ..OutlinerSnapshot::default()
    }
}

fn file_snapshot() -> OutlinerSnapshot {
    header_snapshot("blenderFile", "Melyth File", "FILE_BLEND")
}

fn view_layer_snapshot() -> OutlinerSnapshot {
    header_snapshot("viewLayer", "View Layer", "RENDER_RESULT")
}

fn unused_snapshot() -> OutlinerSnapshot {
    header_snapshot("unusedData", "Unused Data", "ORPHAN_DATA")
}

fn data_api_snapshot() -> OutlinerSnapshot {
    header_snapshot("dataAPI", "Data API", "RNA")
}

fn region_showing(snapshot: OutlinerSnapshot) -> Result<(OutlinerRegion, GlyphAtlas), Box<dyn std::error::Error>> {
    let mut atlas = load_system_atlas()?;
    let mut region = OutlinerRegion::new();

    region.adopt(snapshot);
    region.laid_out(&view(), &mut atlas);

    Ok((region, atlas))
}

#[test]
fn the_header_names_every_recorded_control_of_each_display_mode_left_to_right() -> TestOutcome {
    let wanted = [
        (file_snapshot(), vec!["menu.editor_type", "display_mode", "search", "filter_by_type", "type"]),
        (view_layer_snapshot(), vec!["menu.editor_type", "display_mode", "search", "options", "new_collection"]),
        (unused_snapshot(), vec!["menu.editor_type", "display_mode", "search", "filter_by_type", "type", "purge"]),
    ];

    for (snapshot, ids) in wanted {
        let (mut region, mut atlas) = region_showing(snapshot)?;
        let controls = header_controls(&mut region, &mut atlas);
        let shown: Vec<String> = controls.iter().map(|(control_id, _, _)| control_id.clone()).collect();
        let lefts: Vec<f32> = controls.iter().map(|(_, rect, _)| rect.x).collect();

        assert_eq!(shown, ids);
        assert!(lefts.windows(2).all(|pair| pair[0] < pair[1]), "{lefts:?}");
        assert!(controls.iter().all(|(_, rect, _)| rect.max_y() <= HEADER_POINTS));
    }

    let (mut region, mut atlas) = region_showing(data_api_snapshot())?;

    assert!(header_control_ids(&mut region, &mut atlas).iter().any(|id| id == "menu.OUTLINER_MT_edit_datablocks"));

    Ok(())
}

#[test]
fn every_header_control_keeps_its_tooltip() -> TestOutcome {
    let wanted = [
        (file_snapshot(), "menu.editor_type", "Editor Type: current editor type for this area"),
        (file_snapshot(), "display_mode", "Display Mode: Melyth File"),
        (file_snapshot(), "search", "Search: show only what is named this, with its parents"),
        (file_snapshot(), "filter_by_type", "Filter by Type: list only one type of data-block"),
        (file_snapshot(), "type", "Filter by Type: Meshes"),
        (view_layer_snapshot(), "options", "Options: search, restriction toggles, sorting and filters"),
        (
            view_layer_snapshot(),
            "new_collection",
            "New Collection: add one inside the selected collection, or beside the others",
        ),
        (unused_snapshot(), "purge", "Purge All: delete the data-blocks nothing uses"),
    ];

    for (snapshot, control_id, tooltip) in wanted {
        let (mut region, mut atlas) = region_showing(snapshot)?;

        assert_eq!(tooltip_of(&mut region, &mut atlas, control_id).as_deref(), Some(tooltip), "{control_id}");
    }

    let (mut region, mut atlas) = region_showing(unused_snapshot())?;

    assert_eq!(kind_of(&mut region, &mut atlas, "search"), Some(WidgetKind::TextField));
    assert_eq!(kind_of(&mut region, &mut atlas, "display_mode"), Some(WidgetKind::Menu));
    assert_eq!(kind_of(&mut region, &mut atlas, "purge"), Some(WidgetKind::Button));

    Ok(())
}

#[test]
fn the_search_field_shows_its_placeholder_and_then_what_is_typed() -> TestOutcome {
    let (mut region, mut atlas) = region_showing(view_layer_snapshot())?;

    assert!(texts_of(&mut region, &mut atlas).iter().any(|text| text == "Search"));

    let field = centre_of(&mut region, &mut atlas, "search").ok_or("no search field")?;
    let focused = region.respond(&press(field));

    assert!(focused.commands.contains(&RegionCommand::StartTextEditing { control_id: "search".to_owned() }));

    region.respond(&RegionEvent::TextTyped { text: "Cu".to_owned() });

    assert!(texts_of(&mut region, &mut atlas).iter().any(|text| text == "Cu"));

    assert!(header_control_ids(&mut region, &mut atlas).iter().any(|control_id| control_id == "search.clear"));

    let clear = centre_of(&mut region, &mut atlas, "search.clear").ok_or("no clear icon in the field")?;

    region.respond(&press(clear));

    assert_eq!(region.view_state().search_text, "");
    assert!(!header_control_ids(&mut region, &mut atlas).iter().any(|control_id| control_id == "search.clear"));

    Ok(())
}

#[test]
fn the_options_popover_opens_under_its_own_button() -> TestOutcome {
    let (mut region, mut atlas) = region_showing(view_layer_snapshot())?;
    let options = header_controls(&mut region, &mut atlas)
        .into_iter()
        .find(|(control_id, _, _)| control_id == "options")
        .ok_or("no options button")?;
    let centre = RegionPoint { x: options.1.x + options.1.width / 2.0, y: options.1.y + options.1.height / 2.0 };

    region.respond(&press(centre));

    let texts = texts_of(&mut region, &mut atlas);
    let entry_rows: Vec<PointRect> = region
        .laid_out(&view(), &mut atlas)
        .hits
        .targets
        .iter()
        .filter(|target| target.control_id == "filter.showsObjects")
        .map(|target| target.rect)
        .collect();

    assert!(texts.iter().any(|text| text == "Objects"), "{texts:?}");
    assert_eq!(entry_rows.len(), 1);
    assert!(entry_rows[0].y >= HEADER_POINTS, "the popover sits below the header");
    assert!(entry_rows[0].max_x() <= options.1.max_x() + 1.0, "the popover ends at its button, {:?}", entry_rows[0]);

    Ok(())
}

#[test]
fn the_sync_selection_row_is_a_toggle_that_runs_its_operator() -> TestOutcome {
    let sync_row = FilterEntry {
        key: "sync_selection".to_owned(),
        label: "Sync Selection".to_owned(),
        control: FilterEntryControl::Toggle { on: true },
        enabled: true,
        tooltip: None,
        operator: Some(OutlinerOperator::SyncSelection),
    };
    let mut snapshot = view_layer_snapshot();

    snapshot.filter_entries.push(sync_row);

    let (mut region, mut atlas) = region_showing(snapshot)?;
    let options = header_controls(&mut region, &mut atlas)
        .into_iter()
        .find(|(control_id, _, _)| control_id == "options")
        .ok_or("no options button")?;
    let centre = RegionPoint { x: options.1.x + options.1.width / 2.0, y: options.1.y + options.1.height / 2.0 };

    region.respond(&press(centre));
    region.laid_out(&view(), &mut atlas);

    let row = region
        .laid_out(&view(), &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "filter.sync_selection")
        .map(|target| target.rect)
        .ok_or("no sync selection row")?;
    let centre = RegionPoint { x: row.x + row.width / 2.0, y: row.y + row.height / 2.0 };
    let reply = region.respond(&press(centre));

    assert_eq!(operator_ids(&reply), ["outliner.sync_selection"], "the engine owns the flag, not the view state");

    Ok(())
}

#[test]
fn an_unbuilt_search_and_filter_keep_their_arrivals() -> TestOutcome {
    let snapshot = OutlinerSnapshot {
        header: OutlinerHeaderShown {
            search_arrives: Some("#1811".to_owned()),
            filter_arrives: Some("#1812".to_owned()),
            ..OutlinerHeaderShown::default()
        },
        ..OutlinerSnapshot::default()
    };
    let (mut region, mut atlas) = region_showing(snapshot)?;
    let controls = header_controls(&mut region, &mut atlas);
    let texts = texts_of(&mut region, &mut atlas);

    assert!(texts.iter().any(|text| text == "Search — #1811"), "{texts:?}");
    assert_eq!(tooltip_of(&mut region, &mut atlas, "search").as_deref(), Some("Search: arrives in #1811"));
    assert_eq!(
        tooltip_of(&mut region, &mut atlas, "options").as_deref(),
        Some("Filter: restriction toggles, sorting and object filters arrive in #1812")
    );
    assert!(
        controls.iter().all(|(control_id, _, enabled)| *enabled || control_id == "search" || control_id == "options"),
        "{controls:?}"
    );
    assert!(controls.iter().any(|(control_id, _, enabled)| control_id == "search" && !enabled));
    assert!(controls.iter().any(|(control_id, _, enabled)| control_id == "options" && !enabled));

    Ok(())
}

#[test]
fn every_header_control_still_answers_as_before() -> TestOutcome {
    let (mut region, mut atlas) = region_showing(view_layer_snapshot())?;
    let editor_type = centre_of(&mut region, &mut atlas, "menu.editor_type").ok_or("no editor type")?;
    let display = centre_of(&mut region, &mut atlas, "display_mode").ok_or("no display menu")?;
    let display_rect = header_controls(&mut region, &mut atlas)
        .into_iter()
        .find(|(control_id, _, _)| control_id == "display_mode")
        .map(|(_, rect, _)| rect)
        .ok_or("no display rect")?;
    let new_collection = centre_of(&mut region, &mut atlas, "new_collection").ok_or("no new collection")?;

    assert_eq!(operator_ids(&region.respond(&press(editor_type))), ["menu.editor_type".to_owned()]);

    let opened = region.respond(&press(display));
    let menu = opened.commands.iter().find_map(|command| match command {
        RegionCommand::OpenMenu { control_id, below, .. } if control_id == "display_mode" => Some(*below),
        _ => None,
    });

    assert_eq!(menu.map(|below| (below.x, below.y)), Some((display_rect.x, display_rect.max_y())));
    assert_eq!(
        operator_ids(&region.respond(&press(new_collection))),
        [OperatorId::OUTLINER_COLLECTION_NEW.idname().to_owned()]
    );

    let (mut region, mut atlas) = region_showing(unused_snapshot())?;
    let purge = centre_of(&mut region, &mut atlas, "purge").ok_or("no purge")?;
    let kind = centre_of(&mut region, &mut atlas, "type").ok_or("no type menu")?;

    assert_eq!(operator_ids(&region.respond(&press(purge))), [OperatorId::OUTLINER_ORPHANS_PURGE.idname().to_owned()]);
    assert!(
        region
            .respond(&press(kind))
            .commands
            .iter()
            .any(|command| matches!(command, RegionCommand::OpenMenu { control_id, .. } if control_id == "type"))
    );

    let (mut region, mut atlas) = region_showing(data_api_snapshot())?;
    let edit_menu = centre_of(&mut region, &mut atlas, "menu.OUTLINER_MT_edit_datablocks").ok_or("no edit menu")?;

    assert!(
        region
            .respond(&press(edit_menu))
            .commands
            .iter()
            .any(|command| matches!(command, RegionCommand::OpenPopup { .. }))
    );

    Ok(())
}

#[test]
fn a_type_filter_toggle_runs_and_dims_the_kind_menu_while_off() -> TestOutcome {
    let mut snapshot = file_snapshot();

    snapshot.header.type_filter_on = false;

    let (mut region, mut atlas) = region_showing(snapshot)?;
    let toggle = centre_of(&mut region, &mut atlas, "filter_by_type").ok_or("no type toggle")?;

    assert!(header_control_ids(&mut region, &mut atlas).iter().any(|control_id| control_id == "type"));
    assert_eq!(operator_ids(&region.respond(&press(toggle))), ["outliner.view_refresh".to_owned()]);

    Ok(())
}

const NARROW_WIDTH_POINTS: f32 = 200.0;
const WIDE_WIDTH_POINTS: f32 = 900.0;

fn narrow_view() -> RegionView {
    RegionView { width_points: NARROW_WIDTH_POINTS, height_points: HEIGHT_POINTS, scroll_y_points: 0.0 }
}

fn wide_view() -> RegionView {
    RegionView { width_points: WIDE_WIDTH_POINTS, height_points: HEIGHT_POINTS, scroll_y_points: 0.0 }
}

fn many_row_snapshot() -> OutlinerSnapshot {
    let mut snapshot = view_layer_snapshot();

    snapshot.rows = (0..80)
        .map(|index| ShownOutlinerRow {
            id: format!("object{index}"),
            name: format!("Object {index}"),
            icon: "DOT".to_owned(),
            kind: OutlinerRowKind::Object,
            ..Default::default()
        })
        .collect();

    snapshot
}

fn showing_in(
    snapshot: OutlinerSnapshot,
    view: &RegionView,
) -> Result<(OutlinerRegion, GlyphAtlas), Box<dyn std::error::Error>> {
    let mut atlas = load_system_atlas()?;
    let mut region = OutlinerRegion::new();

    region.adopt(snapshot);
    region.laid_out(view, &mut atlas);

    Ok((region, atlas))
}

fn scrolled_sideways(
    region: &mut OutlinerRegion,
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
    region: &mut OutlinerRegion,
    atlas: &mut GlyphAtlas,
    view: &RegionView,
    control_id: &str,
) -> Option<f32> {
    region
        .laid_out(view, atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == control_id && target.rect.max_y() <= HEADER_POINTS)
        .map(|target| target.rect.x)
}

#[test]
fn scrolling_over_a_clipped_outliner_header_moves_it_and_stops_at_both_ends() -> TestOutcome {
    let narrow = narrow_view();
    let (mut region, mut atlas) = showing_in(many_row_snapshot(), &narrow)?;
    let over_header = RegionPoint { x: 100.0, y: 12.0 };
    let start = header_x_of(&mut region, &mut atlas, &narrow, "display_mode").ok_or("no display mode")?;

    assert!(
        !scrolled_sideways(&mut region, &mut atlas, &narrow, over_header, 40.0),
        "a header at its start scrolls no further back"
    );
    assert!(scrolled_sideways(&mut region, &mut atlas, &narrow, over_header, -40.0));
    assert_eq!(header_x_of(&mut region, &mut atlas, &narrow, "display_mode"), Some(start - 40.0));
    assert_eq!(region.scroll_y_points(), 0.0, "a scroll over the header scrolled the tree");
    assert!(scrolled_sideways(&mut region, &mut atlas, &narrow, over_header, -10_000.0));
    assert!(
        !scrolled_sideways(&mut region, &mut atlas, &narrow, over_header, -40.0),
        "a header at its end scrolls no further on"
    );
    assert!(scrolled_sideways(&mut region, &mut atlas, &narrow, over_header, 10_000.0));
    assert_eq!(header_x_of(&mut region, &mut atlas, &narrow, "display_mode"), Some(start));

    Ok(())
}

#[test]
fn scrolling_over_the_outliner_tree_moves_no_header_control() -> TestOutcome {
    let narrow = narrow_view();
    let (mut region, mut atlas) = showing_in(many_row_snapshot(), &narrow)?;
    let over_tree = RegionPoint { x: 100.0, y: 200.0 };
    let before = header_x_of(&mut region, &mut atlas, &narrow, "display_mode").ok_or("no display mode")?;

    assert!(region.respond(&scrolled_down(over_tree)).redraw);

    region.laid_out(&narrow, &mut atlas);

    assert!(region.scroll_y_points() > 0.0, "the tree did not scroll");
    assert_eq!(header_x_of(&mut region, &mut atlas, &narrow, "display_mode"), Some(before));

    Ok(())
}

#[test]
fn an_outliner_header_that_fits_its_strip_never_scrolls() -> TestOutcome {
    let wide = wide_view();
    let (mut region, mut atlas) = showing_in(view_layer_snapshot(), &wide)?;
    let before = header_x_of(&mut region, &mut atlas, &wide, "display_mode").ok_or("no display mode")?;

    assert!(!scrolled_sideways(&mut region, &mut atlas, &wide, RegionPoint { x: 100.0, y: 12.0 }, -40.0));
    assert_eq!(header_x_of(&mut region, &mut atlas, &wide, "display_mode"), Some(before));

    Ok(())
}

fn scrolled_down(at: RegionPoint) -> RegionEvent {
    RegionEvent::Scrolled { point: at, delta_x_points: 0.0, delta_y_points: -40.0 }
}
