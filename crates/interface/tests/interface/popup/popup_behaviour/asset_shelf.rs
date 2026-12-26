use melyth_interface::hit_path::menu_choice::ChoiceMenuOperation;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::operations::shelf_pick::ShelfPick;
use melyth_interface::popup::asset_shelf_spec::{AssetShelfSpec, ShelfEntry, ShelfLibrary};
use melyth_interface::popup::popup_geometry::PopupPlacement;
use melyth_interface::popup::popup_region::PopupRegion;
use melyth_interface::popup::popup_reply::PickedValue;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;

use crate::support::{
    TestOutcome, at, key, load_system_atlas, moved, open_in, pressed, scrolled, spec_of, target_centre, typed,
};
use melyth_interface::popup::asset_shelf_region::AssetShelfRegion;

fn entry(name: &str, catalog: &str) -> ShelfEntry {
    ShelfEntry {
        name: name.to_owned(),
        icon: "BRUSH_DATA".to_owned(),
        catalog: catalog.to_owned(),
        picture: None,
        enabled: true,
        tooltip: None,
        drag_payload: None,
        asset: None,
    }
}

fn brushes() -> AssetShelfSpec {
    let mut entries: Vec<ShelfEntry> = (0..30).map(|index| entry(&format!("Draw {index}"), "Draw")).collect();

    entries.push(entry("Smooth", "Filter"));
    entries.push(entry("Grab", "Transform"));

    AssetShelfSpec {
        entries,
        catalogs: vec!["Draw".to_owned(), "Filter".to_owned(), "Transform".to_owned()],
        libraries: vec![
            ShelfLibrary { identifier: "all".to_owned(), label: "All Libraries".to_owned(), arrives: None },
            ShelfLibrary {
                identifier: "online".to_owned(),
                label: "Online Essentials".to_owned(),
                arrives: Some("#156".to_owned()),
            },
        ],
        library: "all".to_owned(),
        hidden_catalogs: Vec::new(),
        tab: String::new(),
        preview_points: 48.0,
        shows_names: false,
        chosen: Some("Smooth".to_owned()),
        width_points: 520.0,
        height_points: 300.0,
        docked: false,
        shelf: None,
    }
}

fn shelf_of(stack: &PopupStack) -> Option<&AssetShelfRegion> {
    stack.popups().iter().find_map(|popup| match &popup.region {
        PopupRegion::AssetShelf(shelf) => Some(shelf),
        _ => None,
    })
}

fn open_shelf(stack: &mut PopupStack) -> TestOutcome {
    let mut atlas = load_system_atlas()?;

    open_in(
        stack,
        &mut atlas,
        spec_of(PopupContent::AssetShelf(brushes()), at(700.0, 450.0), PopupPlacement::CentredOnAnchor),
    )?;

    Ok(())
}

#[test]
fn tabs_and_search_filter_the_tiles() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_shelf(&mut stack)?;

    let all = shelf_of(&stack).map(|shelf| shelf.shown_entries().len());
    let tab = target_centre(&mut stack, &mut atlas, "tab.Filter")?;
    let tab_reply = stack.respond(&pressed(tab.x, tab.y), 0.0, &mut atlas);
    let filtered = shelf_of(&stack).map(|shelf| shelf.shown_entries().len());
    let all_tab = target_centre(&mut stack, &mut atlas, "tab.all")?;

    stack.respond(&pressed(all_tab.x, all_tab.y), 0.0, &mut atlas);
    stack.respond(&typed("gr"), 0.0, &mut atlas);

    let searched = shelf_of(&stack).map(|shelf| shelf.shown_entries().len());

    stack.respond(&key("delete"), 0.0, &mut atlas);

    let shortened = shelf_of(&stack).map(|shelf| shelf.search().to_owned());

    assert_eq!(all, Some(32));
    assert_eq!(
        tab_reply.choices.first().map(|choice| &choice.picked),
        Some(&shelf_picked(ShelfPick::Tab("Filter".to_owned())))
    );
    assert_eq!(filtered, Some(1));
    assert_eq!(searched, Some(1));
    assert_eq!(shortened.as_deref(), Some("g"));

    Ok(())
}

#[test]
fn a_tile_picks_its_asset_and_shows_its_name_as_a_tooltip() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_shelf(&mut stack)?;

    let tile = target_centre(&mut stack, &mut atlas, "Draw 1")?;
    let hover = stack.respond(&moved(tile.x, tile.y), 0.0, &mut atlas);
    let press = stack.respond(&pressed(tile.x, tile.y), 0.0, &mut atlas);

    assert_eq!(hover.tooltip.as_deref(), Some("Draw 1"));
    assert_eq!(press.choices.first().map(|choice| choice.control_id.as_str()), Some("Draw 1"));
    assert!(stack.is_empty());

    Ok(())
}

#[test]
fn the_display_and_catalog_menus_change_the_shelf() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_shelf(&mut stack)?;

    let display = target_centre(&mut stack, &mut atlas, "display")?;

    stack.respond(&pressed(display.x, display.y), 0.0, &mut atlas);

    let size = target_centre(&mut stack, &mut atlas, "size.96")?;
    let sized = stack.respond(&pressed(size.x, size.y), 0.0, &mut atlas);
    let catalogs = target_centre(&mut stack, &mut atlas, "catalogs")?;

    stack.respond(&pressed(catalogs.x, catalogs.y), 0.0, &mut atlas);

    let draw = target_centre(&mut stack, &mut atlas, "catalog.Draw")?;

    stack.respond(&pressed(draw.x, draw.y), 0.0, &mut atlas);

    let after_hiding = shelf_of(&stack).map(|shelf| shelf.shown_entries().len());
    let tile = shelf_of(&stack).map(|shelf| shelf.tile_rect(0).width);

    assert_eq!(
        sized.choices.first().map(|choice| (choice.control_id.as_str(), &choice.picked)),
        Some(("display", &shelf_picked(ShelfPick::PreviewSize { points: 96.0 })))
    );
    assert_eq!(after_hiding, Some(2));
    assert_eq!(tile, Some(96.0));
    assert_eq!(stack.popups().len(), 1);

    Ok(())
}

#[test]
fn the_tiles_scroll_within_their_area() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let large = AssetShelfSpec { preview_points: 96.0, ..brushes() };

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::AssetShelf(large), at(700.0, 450.0), PopupPlacement::CentredOnAnchor),
    )?;

    let before = shelf_of(&stack).map(|shelf| shelf.tile_rect(0).y).ok_or("no shelf")?;
    let scrolled_reply = stack.respond(&scrolled(700.0, 450.0, -40.0), 0.0, &mut atlas);
    let after = shelf_of(&stack).map(|shelf| shelf.tile_rect(0).y).ok_or("no shelf")?;
    let back = stack.respond(&scrolled(700.0, 450.0, 400.0), 0.0, &mut atlas);
    let top = shelf_of(&stack).map(|shelf| shelf.tile_rect(0).y).ok_or("no shelf")?;

    assert!(scrolled_reply.redraw && (before - after - 40.0).abs() < 0.01);
    assert!(back.redraw && (top - before).abs() < 0.01);

    Ok(())
}

fn shelf_picked(pick: ShelfPick) -> PickedValue {
    PickedValue::Operation(ChoiceMenuOperation::Region(PressedOperation::AssetShelf(pick)))
}
