use melyth_action_values::asset_catalog::weak_reference::AssetWeakReference;
use melyth_interface::hit_path::drag_payload::DragPayload;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::region_event::{
    CursorShape, KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent,
};
use melyth_interface::popup::asset_shelf_dock_region::{AssetShelfDockRegion, DRAG_THRESHOLD_POINTS};
use melyth_interface::popup::asset_shelf_region::snapped_dock_height_points;
use melyth_interface::popup::asset_shelf_spec::{AssetShelfSpec, ShelfEntry};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::support::{TestOutcome, load_system_atlas};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::operations::pose_asset_press::{PoseAssetEdit, PoseAssetPress};
use melyth_interface::operations::shelf_pick::ShelfPick;
use melyth_interface::popup::viewport_shelf::POSE_SHELF;

fn node_entry(name: &str) -> ShelfEntry {
    ShelfEntry {
        name: name.to_owned(),
        icon: "MESH_CUBE".to_owned(),
        catalog: "Geometry".to_owned(),
        picture: Some(7),
        enabled: true,
        tooltip: None,
        drag_payload: Some(format!("node_group:{name}")),
        asset: None,
    }
}

fn shelf() -> AssetShelfSpec {
    AssetShelfSpec {
        entries: vec![node_entry("Scatter"), node_entry("Array")],
        catalogs: vec!["Geometry".to_owned()],
        libraries: Vec::new(),
        library: "all".to_owned(),
        hidden_catalogs: Vec::new(),
        tab: String::new(),
        preview_points: 64.0,
        shows_names: true,
        chosen: None,
        width_points: 600.0,
        height_points: 140.0,
        docked: false,
        shelf: None,
    }
}

fn moved(x: f32, y: f32) -> RegionEvent {
    RegionEvent::PointerMoved { point: RegionPoint { x, y }, modifiers: KeyModifiers::default() }
}

fn pressed(x: f32, y: f32) -> RegionEvent {
    RegionEvent::PointerPressed {
        point: RegionPoint { x, y },
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    }
}

fn released(x: f32, y: f32) -> RegionEvent {
    RegionEvent::PointerReleased {
        point: RegionPoint { x, y },
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    }
}

#[test]
fn dragging_the_top_edge_asks_the_host_for_a_new_height() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut dock = AssetShelfDockRegion::new(shelf());

    dock.laid_out(&mut atlas);

    let hover = dock.respond(&moved(300.0, 1.0));

    dock.respond(&pressed(300.0, 1.0));

    let grown = dock.respond(&moved(300.0, -40.0));
    let squashed = dock.respond(&moved(300.0, 500.0));

    dock.respond(&released(300.0, 500.0));

    assert_eq!(hover.cursor, CursorShape::VerticalResize);
    assert_eq!(grown.commands, vec![RegionCommand::ResizeRegion { height_points: 180.0 }]);
    assert_eq!(
        squashed.commands,
        vec![RegionCommand::ResizeRegion { height_points: AssetShelfDockRegion::smallest_height_points() }]
    );

    Ok(())
}

#[test]
fn dragging_a_tile_hands_its_payload_to_the_host() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut dock = AssetShelfDockRegion::new(shelf());
    let (_, hits) = dock.laid_out(&mut atlas);
    let tile = hits.targets.iter().find(|target| target.control_id == "Array").ok_or("no tile")?.rect;
    let centre = (tile.x + tile.width * 0.5, tile.y + tile.height * 0.5);

    let pressed_reply = dock.respond(&pressed(centre.0, centre.1));
    let small = dock.respond(&moved(centre.0 + DRAG_THRESHOLD_POINTS * 0.5, centre.1));
    let dragged = dock.respond(&moved(centre.0 + DRAG_THRESHOLD_POINTS * 2.0, centre.1));

    assert!(pressed_reply.commands.is_empty() && small.commands.is_empty());
    assert_eq!(
        dragged.commands,
        vec![RegionCommand::StartDrag { payload: DragPayload::Named("node_group:Array".to_owned()), from: tile }]
    );

    Ok(())
}

fn pose_shelf(asset: &AssetWeakReference) -> AssetShelfSpec {
    let pose = ShelfEntry { drag_payload: None, asset: Some(asset.clone()), ..node_entry("Fist") };

    AssetShelfSpec { entries: vec![pose], shelf: Some(POSE_SHELF.to_owned()), ..shelf() }
}

#[test]
fn a_pose_is_applied_by_a_click_blended_by_a_drag_and_offers_a_menu() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let asset = AssetWeakReference { relative_asset_identifier: "Action/Fist".to_owned(), ..Default::default() };
    let mut dock = AssetShelfDockRegion::new(pose_shelf(&asset));
    let (_, hits) = dock.laid_out(&mut atlas);
    let tile = hits.targets.iter().find(|target| target.control_id == "Fist").ok_or("no tile")?.rect;
    let (x, y) = (tile.x + tile.width * 0.5, tile.y + tile.height * 0.5);
    let asked = |edit: PoseAssetEdit| {
        vec![RegionCommand::RunOperator {
            operation: PressedOperation::PoseAsset(PoseAssetPress { asset: asset.clone(), edit }),
        }]
    };

    assert!(dock.respond(&pressed(x, y)).commands.is_empty());
    assert_eq!(dock.respond(&released(x, y)).commands, asked(PoseAssetEdit::Apply { flipped: false }));

    dock.respond(&pressed(x, y));

    let dragged = dock.respond(&moved(x + DRAG_THRESHOLD_POINTS * 2.0, y));

    assert_eq!(dragged.commands, asked(PoseAssetEdit::Blend { flipped: false, held: true }));
    assert!(dock.respond(&released(x, y)).commands.is_empty());

    let menu = dock.respond(&RegionEvent::PointerPressed {
        point: RegionPoint { x, y },
        button: LogicalPointerButton::Secondary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });

    assert_eq!(menu.commands, asked(PoseAssetEdit::OpenMenu));

    Ok(())
}

#[test]
fn the_display_button_of_a_brush_shelf_opens_its_settings() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut dock = AssetShelfDockRegion::new(AssetShelfSpec { shelf: Some("brush_sculpt".to_owned()), ..shelf() });
    let (_, hits) = dock.laid_out(&mut atlas);
    let display = hits.targets.iter().find(|target| target.control_id == "display").ok_or("no display")?.rect;

    let opened = dock.respond(&pressed(display.x + 2.0, display.y + 2.0));
    let settings = PressedOperation::Popover { panel: "ASSETSHELF_PT_display".to_owned() };

    assert_eq!(opened.commands, vec![RegionCommand::RunOperator { operation: settings }]);

    Ok(())
}

#[test]
fn the_display_menu_opens_as_a_host_menu_and_its_choice_comes_back() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut dock = AssetShelfDockRegion::new(shelf());
    let (_, hits) = dock.laid_out(&mut atlas);
    let display = hits.targets.iter().find(|target| target.control_id == "display").ok_or("no display")?.rect;

    let opened = dock.respond(&pressed(display.x + 2.0, display.y + 2.0));
    let menu = opened.commands.iter().find_map(|command| match command {
        RegionCommand::OpenOperationMenu { control_id, choices, .. } => Some((control_id.clone(), choices.clone())),
        _ => None,
    });
    let (control_id, choices) = menu.ok_or("no menu")?;
    let size_96 = PressedOperation::AssetShelf(ShelfPick::PreviewSize { points: 96.0 });
    let chosen = dock.respond(&RegionEvent::MenuChosen {
        control_id: control_id.clone(),
        choice: MenuChoice::Region(size_96.clone()),
    });

    dock.laid_out(&mut atlas);

    assert_eq!(control_id, "display");
    assert!(
        choices
            .iter()
            .any(|choice| choice.option.identifier == "size.64" && choice.option.label.starts_with('\u{2713}'))
    );
    assert!(choices.iter().any(|choice| choice.operation == size_96));
    assert_eq!(chosen.commands, vec![RegionCommand::RunOperator { operation: size_96 }]);
    assert_eq!(dock.shelf().tile_rect(0).width, 96.0);

    Ok(())
}

#[test]
fn a_tab_press_and_a_resize_reach_the_host() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut dock = AssetShelfDockRegion::new(shelf());
    let (_, hits) = dock.laid_out(&mut atlas);
    let tab = hits.targets.iter().find(|target| target.control_id == "tab.Geometry").ok_or("no tab")?.rect;

    let tabbed = dock.respond(&pressed(tab.x + 2.0, tab.y + 2.0));
    let resized =
        dock.respond(&RegionEvent::Resized { width_points: 300.0, height_points: 200.0, pixels_per_point: 2.0 });

    assert_eq!(
        tabbed.commands,
        vec![RegionCommand::RunOperator {
            operation: PressedOperation::AssetShelf(ShelfPick::Tab("Geometry".to_owned()))
        }]
    );
    assert!(resized.redraw && dock.needs_paint() && dock.shelf().size_points() == (300.0, 200.0));

    Ok(())
}

#[test]
fn a_docked_shelf_shows_whole_rows_only_as_the_reference_snaps_its_region() {
    let one_row = AssetShelfSpec { preview_points: 48.0, shows_names: false, ..shelf() };
    let chrome = 4.0 + 24.0 + 2.0 * 6.0;

    assert_eq!(snapped_dock_height_points(&one_row, 120.0), chrome + 48.0);
    assert_eq!(snapped_dock_height_points(&one_row, 10.0), chrome + 48.0);
    assert_eq!(snapped_dock_height_points(&one_row, chrome + 48.0 * 2.0 + 12.0 + 5.0), chrome + 48.0 * 2.0 + 12.0);
    assert_eq!(snapped_dock_height_points(&shelf(), 140.0), chrome + 64.0 + 14.0);
}

fn many_catalogs(width_points: f32) -> AssetShelfSpec {
    let catalogs: Vec<String> = (0..12).map(|index| format!("Catalog {index}")).collect();
    let entries = (0..60)
        .map(|index| ShelfEntry {
            catalog: catalogs[index % catalogs.len()].clone(),
            ..node_entry(&format!("Brush {index}"))
        })
        .collect();

    AssetShelfSpec { entries, catalogs, width_points, ..shelf() }
}

fn tab_ids(dock: &mut AssetShelfDockRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    let (_, hits) = dock.laid_out(atlas);

    hits.targets
        .iter()
        .filter(|target| target.control_id.starts_with("tab."))
        .map(|target| target.control_id.clone())
        .collect()
}

#[test]
fn tabs_wider_than_the_header_scroll_sideways_under_the_wheel() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut dock = AssetShelfDockRegion::new(many_catalogs(420.0));
    let at_first = tab_ids(&mut dock, &mut atlas);
    let header = RegionPoint { x: 120.0, y: 16.0 };
    let reply = dock.respond(&RegionEvent::Scrolled { point: header, delta_x_points: 0.0, delta_y_points: -4000.0 });
    let scrolled = tab_ids(&mut dock, &mut atlas);

    assert!(
        at_first.contains(&"tab.all".to_owned()) && !at_first.contains(&"tab.Catalog 11".to_owned()),
        "{at_first:?}"
    );
    assert!(reply.redraw);
    assert!(
        scrolled.contains(&"tab.Catalog 11".to_owned()) && !scrolled.contains(&"tab.all".to_owned()),
        "{scrolled:?}"
    );

    Ok(())
}

#[test]
fn the_tiles_keep_their_scroll_when_the_shelf_is_adopted_again() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let spec = many_catalogs(420.0);
    let mut dock = AssetShelfDockRegion::new(spec.clone());

    dock.laid_out(&mut atlas);
    dock.respond(&RegionEvent::Scrolled {
        point: RegionPoint { x: 100.0, y: 100.0 },
        delta_x_points: 0.0,
        delta_y_points: -80.0,
    });

    let scrolled_first = dock
        .laid_out(&mut atlas)
        .1
        .targets
        .iter()
        .find(|target| target.control_id == "Brush 6")
        .map(|target| target.rect.y);

    dock.adopt(AssetShelfSpec { chosen: Some("Brush 3".to_owned()), ..spec }, 420.0, 140.0);

    let after_adopt = dock
        .laid_out(&mut atlas)
        .1
        .targets
        .iter()
        .find(|target| target.control_id == "Brush 6")
        .map(|target| target.rect.y);

    assert!(scrolled_first.is_some());
    assert_eq!(scrolled_first, after_adopt);

    Ok(())
}
