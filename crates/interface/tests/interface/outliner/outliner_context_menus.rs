use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{
    KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply,
};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::outliner::outliner_area_request::OutlinerAreaRequest;
use melyth_interface::outliner::outliner_context_menu::{
    COLLECTION_MENU, CONTEXT_MENU, EDIT_DATA_BLOCKS_MENU, NEW_COLLECTION_MENU, OBJECT_MENU, OutlinerPopup,
    VIEW_PIE_MENU,
};
use melyth_interface::outliner::outliner_operator::OutlinerOperator;
use melyth_interface::outliner::outliner_region::OutlinerRegion;
use melyth_interface::outliner::outliner_snapshot::{
    OpenChange, OutlinerDisplayShown, OutlinerHeaderShown, OutlinerRowKind, OutlinerSnapshot, ShownOutlinerRow,
};
use melyth_interface::outliner::outliner_view_state::OutlinerViewOpening;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const HEADER_POINTS: f32 = 26.0;
const EDIT_MENU_CONTROL: &str = "menu.OUTLINER_MT_edit_datablocks";

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn view() -> RegionView {
    RegionView { width_points: 320.0, height_points: 420.0, scroll_y_points: 0.0 }
}

fn row_centre(index: usize) -> RegionPoint {
    RegionPoint { x: 120.0, y: HEADER_POINTS + 1.0 + 20.0 * index as f32 + 10.0 }
}

fn header_control_centre(region: &mut OutlinerRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<RegionPoint> {
    region
        .laid_out(&view(), atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == control_id && target.rect.max_y() <= HEADER_POINTS)
        .map(|target| RegionPoint {
            x: target.rect.x + target.rect.width / 2.0,
            y: target.rect.y + target.rect.height / 2.0,
        })
}

fn shown_row(id: &str, name: &str, depth: u32, kind: OutlinerRowKind) -> ShownOutlinerRow {
    ShownOutlinerRow {
        id: id.to_owned(),
        name: name.to_owned(),
        icon: "DOT".to_owned(),
        depth,
        kind,
        has_children: kind != OutlinerRowKind::Object,
        expanded: kind != OutlinerRowKind::Object,
        renamable: kind != OutlinerRowKind::SceneCollection,
        ..Default::default()
    }
}

fn scene_snapshot() -> OutlinerSnapshot {
    OutlinerSnapshot {
        header: OutlinerHeaderShown {
            shows_search: true,
            shows_filter_popover: true,
            ..OutlinerHeaderShown::default()
        },
        rows: vec![
            shown_row("scene", "Scene Collection", 0, OutlinerRowKind::SceneCollection),
            shown_row("scene/collection.1", "Collection", 1, OutlinerRowKind::Collection),
            shown_row("scene/collection.1/object.2", "Cube", 2, OutlinerRowKind::Object),
        ]
        .into(),
        ..OutlinerSnapshot::default()
    }
}

fn right_click(region: &mut OutlinerRegion, point: RegionPoint) -> RegionReply {
    region.respond(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Secondary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    })
}

fn opened_popup(reply: &RegionReply) -> Option<String> {
    reply.commands.iter().find_map(|command| match command {
        RegionCommand::OpenPopup { popup, .. } => Some(popup.id()),
        _ => None,
    })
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

fn laid_out(snapshot: OutlinerSnapshot) -> Result<(OutlinerRegion, GlyphAtlas), Box<dyn std::error::Error>> {
    let mut atlas = GlyphAtlas::new(&std::fs::read(SYSTEM_FONT_PATH)?, 2.0)?;
    let mut region = OutlinerRegion::new();

    region.adopt(snapshot);
    region.laid_out(&view(), &mut atlas);

    Ok((region, atlas))
}

#[test]
fn a_right_click_selects_the_row_and_opens_the_menu_for_its_kind() -> TestOutcome {
    let (mut region, _atlas) = laid_out(scene_snapshot())?;

    let object = right_click(&mut region, row_centre(2));
    let collection = right_click(&mut region, row_centre(1));
    let scene = right_click(&mut region, row_centre(0));
    let empty = right_click(&mut region, row_centre(12));

    assert_eq!(operator_ids(&object), vec!["outliner.item_right_click:scene/collection.1/object.2".to_owned()]);
    assert_eq!(opened_popup(&object), Some(format!("{OBJECT_MENU}|scene/collection.1/object.2")));
    assert_eq!(opened_popup(&collection), Some(format!("{COLLECTION_MENU}|scene/collection.1")));
    assert_eq!(opened_popup(&scene), Some(format!("{NEW_COLLECTION_MENU}|scene")));
    assert_eq!(opened_popup(&empty), Some(CONTEXT_MENU.to_owned()));
    assert!(operator_ids(&empty).is_empty());

    Ok(())
}

#[test]
fn popup_ids_and_menu_picks_round_trip() {
    let popup = OutlinerPopup::of_menu(OBJECT_MENU, Some("scene/collection.1/object.2"));
    let pick = OutlinerOperator::MenuPick {
        operation: "outliner.collection_color_tag_set.color_03".to_owned(),
        row: Some("scene/collection.1".to_owned()),
    };
    let rowless =
        OutlinerOperator::MenuPick { operation: OperatorId::OUTLINER_COLLECTION_NEW.idname().to_owned(), row: None };

    assert_eq!(popup.popup_id(), format!("{OBJECT_MENU}|scene/collection.1/object.2"));
    assert_eq!(OutlinerOperator::parse(&pick.operator_id()), Some(pick));
    assert_eq!(OutlinerOperator::parse(&rowless.operator_id()), Some(rowless));
}

#[test]
fn keys_run_the_view_pie_delete_copy_and_one_level_operators() -> TestOutcome {
    let (mut region, _atlas) = laid_out(scene_snapshot())?;
    let key = |name: &str| RegionEvent::KeyPressed { key: name.to_owned(), modifiers: KeyModifiers::default() };
    let command_key = |name: &str| RegionEvent::KeyPressed {
        key: name.to_owned(),
        modifiers: KeyModifiers { command: true, ..KeyModifiers::default() },
    };

    let pie = region.respond(&key("grave"));
    let delete = region.respond(&key("x"));
    let copy = region.respond(&command_key("c"));
    let one_level = region.respond(&key("numpad_plus"));

    assert_eq!(opened_popup(&pie), Some(VIEW_PIE_MENU.to_owned()));
    assert_eq!(operator_ids(&delete), vec!["outliner.menu:outliner.delete|".to_owned()]);
    assert_eq!(operator_ids(&copy), vec!["outliner.menu:outliner.id_copy|".to_owned()]);
    assert_eq!(operator_ids(&one_level), vec!["outliner.view_refresh".to_owned()]);
    assert_eq!(region.view_state().opening, Some(OutlinerViewOpening::OneLevel { opens: true }));

    Ok(())
}

#[test]
fn area_requests_start_rename_and_open_rows() -> TestOutcome {
    let (mut region, _atlas) = laid_out(scene_snapshot())?;

    let rename = region.adopt_area_request(&OutlinerAreaRequest::StartRename { row: "scene/collection.1".to_owned() });
    let opening = region.adopt_area_request(&OutlinerAreaRequest::Open(OutlinerViewOpening::ExpandedToggle));

    assert!(rename.commands.iter().any(|command| matches!(command, RegionCommand::StartTextEditing { .. })));
    assert_eq!(operator_ids(&opening), vec!["outliner.view_refresh".to_owned()]);
    assert_eq!(region.view_state().opening, Some(OutlinerViewOpening::ExpandedToggle));

    Ok(())
}

#[test]
fn opening_a_row_by_hand_is_kept_until_the_next_snapshot_for_the_workspace_store() -> TestOutcome {
    let (mut region, _atlas) = laid_out(scene_snapshot())?;
    let disclosure = RegionPoint { x: 10.0, y: row_centre(1).y };

    region.respond(&RegionEvent::PointerPressed {
        point: disclosure,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });

    assert_eq!(
        region.view_state().unsaved_open_changes,
        vec![OpenChange { path: "scene/collection.1".to_owned(), open: Some(false) }]
    );

    region.adopt(scene_snapshot());

    assert!(region.view_state().unsaved_open_changes.is_empty());
    assert_eq!(region.opened_rows().get("scene/collection.1"), Some(&false));

    Ok(())
}

#[test]
fn the_data_api_header_shows_an_edit_menu_that_opens_its_popup() -> TestOutcome {
    let snapshot = OutlinerSnapshot {
        display: OutlinerDisplayShown {
            id: "dataAPI".to_owned(),
            title: "Data API".to_owned(),
            icon: "RNA".to_owned(),
            arrives: None,
        },
        header: OutlinerHeaderShown { shows_edit_menu: true, ..OutlinerHeaderShown::default() },
        ..OutlinerSnapshot::default()
    };
    let (mut region, mut atlas) = laid_out(snapshot)?;
    let shows_edit = region
        .laid_out(&view(), &mut atlas)
        .draw
        .items
        .iter()
        .any(|drawn| matches!(drawn, DrawItem::Text(run) if run.text == "Edit"));
    let point = header_control_centre(&mut region, &mut atlas, EDIT_MENU_CONTROL).ok_or("no edit menu")?;

    let pressed = region.respond(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });

    assert!(shows_edit);
    assert_eq!(opened_popup(&pressed), Some(EDIT_DATA_BLOCKS_MENU.to_owned()));

    Ok(())
}
