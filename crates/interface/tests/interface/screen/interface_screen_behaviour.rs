use melyth_interface::image_editor::image_menu_item::ImageMenuItem;
use std::time::{Duration, Instant};

use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_theme::interface_scale::REFERENCE_DEFAULT_TEXT_POINTS;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget, WidgetId, WidgetKind};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{CursorShape, KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;
use melyth_interface::popup::asset_shelf_spec::AssetShelfSpec;
use melyth_interface::popup::asset_shelf_spec::ShelfEntry;
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::area_spacing::{
    AREA_GAP_POINTS, AREA_TOP_INSET_POINTS, SCREEN_SIDE_MARGIN_POINTS, SCREEN_TOP_MARGIN_POINTS,
};
use melyth_interface::screen::draw_list_translation::translated_targets;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::menu_hover_switch::{MenuOpening, OpenMenu};
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
use melyth_interface::screen::screen_reply::{RouteStop, ScreenHitOwner};
use melyth_interface::screen::window_frames::{
    INSPECTOR_OUTLINER_AREA, INSPECTOR_PROPERTIES_AREA, STATUS_BAR_AREA, TOP_BAR_AREA, WORKSPACE_SIDEBAR_AREA,
    WindowChrome, WindowEdge,
};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const SCREEN_EDGE_GROWTH_POINTS: f32 = AREA_GAP_POINTS / 2.0 - SCREEN_SIDE_MARGIN_POINTS;
const SCREEN_TOP_GROWTH_POINTS: f32 = AREA_TOP_INSET_POINTS - SCREEN_TOP_MARGIN_POINTS;
const WINDOW_WIDTH_POINTS: f32 = 1512.0;
const WINDOW_HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;
const DOCK_BLEND_STEPS: usize = 32;
const SWITCH_REPEATS: usize = 200;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?)
}

fn area(id: i64, editor: ScreenEditor) -> ScreenAreaTree {
    ScreenAreaTree::Area { id, editor }
}

fn split(
    id: i64,
    direction: SplitDirection,
    fraction: f32,
    first: ScreenAreaTree,
    second: ScreenAreaTree,
) -> ScreenAreaTree {
    ScreenAreaTree::Split { id, direction, fraction, first: Box::new(first), second: Box::new(second) }
}

fn layout_tree() -> ScreenAreaTree {
    split(4, SplitDirection::Stacked, 0.925, area(1, ScreenEditor::Viewport), area(2, ScreenEditor::Timeline))
}

fn modeling_tree() -> ScreenAreaTree {
    area(1, ScreenEditor::Viewport)
}

fn full_layout_tree() -> ScreenAreaTree {
    split(
        7,
        SplitDirection::SideBySide,
        0.8,
        split(5, SplitDirection::Stacked, 0.85, area(1, ScreenEditor::Viewport), area(2, ScreenEditor::Timeline)),
        split(
            6,
            SplitDirection::Stacked,
            0.35,
            area(3, ScreenEditor::Outliner { display: "view_layer".to_owned() }),
            area(4, ScreenEditor::Properties { tab: "render".to_owned() }),
        ),
    )
}

fn shown_screen(trees: &[(&str, ScreenAreaTree)], atlas: &mut GlyphAtlas) -> InterfaceScreen {
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    for (workspace, tree) in trees {
        screen.show(workspace, Some(tree.clone()));
        screen.composed(atlas);
        screen.note_painted();
    }

    screen
}

fn median_switch(screen: &mut InterfaceScreen, atlas: &mut GlyphAtlas, workspaces: [&str; 2]) -> Duration {
    let mut timings: Vec<Duration> = (0..SWITCH_REPEATS)
        .map(|repeat| {
            let started = Instant::now();

            screen.show(workspaces[repeat % 2], None);

            let items = screen.composed(atlas).map_or(0, |list| list.items.len());

            screen.note_painted();
            assert!(items > 0);

            started.elapsed()
        })
        .collect();

    timings.sort();

    timings[SWITCH_REPEATS / 2]
}

#[test]
fn areas_tile_the_screen_with_the_split_fraction() {
    let tree = layout_tree();
    let frames = tree.area_frames(PointRect::new(0.0, 0.0, 1000.0, 800.0), 2.0);

    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0].rect, PointRect::new(0.0, 0.0, 1000.0, 740.0));
    assert_eq!(frames[1].rect, PointRect::new(0.0, 740.0, 1000.0, 60.0));
}

#[test]
fn a_known_workspace_is_shown_without_its_layout() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&[("layout", layout_tree()), ("modeling", modeling_tree())], &mut atlas);

    assert!(screen.show("layout", None));
    assert!(!screen.show("unknown", None));
    assert_eq!(screen.shown_areas().len(), 2);

    Ok(())
}

#[test]
fn a_switch_keeps_every_region_of_the_other_screen() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&[("full", full_layout_tree()), ("modeling", modeling_tree())], &mut atlas);

    screen.show("full", None);
    assert!(screen.needs_paint());

    let before = screen.composed(&mut atlas).map(|list| list.items.clone()).unwrap_or_default();

    screen.note_painted();
    screen.show("modeling", None);
    screen.composed(&mut atlas);
    screen.note_painted();
    screen.show("full", None);

    let after = screen.composed(&mut atlas).map(|list| list.items.clone()).unwrap_or_default();

    assert_eq!(before, after);

    Ok(())
}

#[test]
fn every_area_is_clipped_inside_its_own_rect() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&[("full", full_layout_tree())], &mut atlas);
    let content_rects: Vec<PointRect> = screen.shown_areas().iter().map(|area| area.content).collect();
    let items = screen.composed(&mut atlas).map(|list| list.items.clone()).unwrap_or_default();
    let clips: Vec<PointRect> = items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::ClipPush(rect) => Some(*rect),
            _ => None,
        })
        .collect();

    for rect in content_rects.iter().filter(|rect| rect.width > 0.0) {
        assert!(clips.contains(rect), "no clip for area content {rect:?}");
    }

    assert_eq!(
        items.iter().filter(|drawn| matches!(drawn, DrawItem::ClipPush(_))).count(),
        items.iter().filter(|drawn| matches!(drawn, DrawItem::ClipPop)).count()
    );

    Ok(())
}

#[test]
fn the_viewport_takes_the_pointer_where_no_chrome_is() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let screen = shown_screen(&[("layout", layout_tree())], &mut atlas);
    let viewport = screen
        .shown_areas()
        .iter()
        .find(|area| area.region().family() == AreaFamily::Viewport)
        .map(|area| area.content)
        .ok_or("no viewport area")?;
    let middle = RegionPoint { x: viewport.x + viewport.width / 2.0, y: viewport.y + viewport.height / 2.0 };

    assert_eq!(screen.hit_owner(middle), ScreenHitOwner::Viewport { area: 1 });

    Ok(())
}

#[test]
fn dragging_a_split_line_moves_the_divider() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&[("layout", layout_tree())], &mut atlas);
    let line_y = (WINDOW_HEIGHT_POINTS * 0.925).round();
    let modifiers = KeyModifiers::default();
    let line_point = RegionPoint { x: 400.0, y: line_y };
    let hovered = screen.respond(&RegionEvent::PointerMoved { point: line_point, modifiers });

    assert_eq!(hovered.cursor, CursorShape::VerticalResize);

    screen.respond(&RegionEvent::PointerPressed {
        point: line_point,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    });
    screen.respond(&RegionEvent::PointerMoved { point: RegionPoint { x: 400.0, y: 450.0 }, modifiers });

    let released = screen.respond(&RegionEvent::PointerReleased {
        point: RegionPoint { x: 400.0, y: 450.0 },
        button: LogicalPointerButton::Primary,
        modifiers,
    });
    let moved = released.divider.ok_or("no divider move")?;

    assert_eq!(moved.split_id, 4);
    assert!((moved.fraction - 0.5).abs() < 1e-3);
    assert!(moved.finished);

    Ok(())
}

#[test]
fn a_switch_between_visited_screens_takes_under_two_milliseconds() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&[("layout", layout_tree()), ("modeling", modeling_tree())], &mut atlas);
    let median = median_switch(&mut screen, &mut atlas, ["layout", "modeling"]);

    println!("layout and modeling switch median {:.1} µs", median.as_secs_f64() * 1e6);
    assert!(median < Duration::from_millis(2));

    let mut full = shown_screen(&[("full", full_layout_tree()), ("modeling", modeling_tree())], &mut atlas);
    let full_median = median_switch(&mut full, &mut atlas, ["full", "modeling"]);

    println!("four area and modeling switch median {:.1} µs", full_median.as_secs_f64() * 1e6);
    assert!(full_median < Duration::from_millis(2));

    Ok(())
}

#[test]
fn a_first_visit_takes_under_five_milliseconds() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);
    let started = Instant::now();

    screen.show("full", Some(full_layout_tree()));
    screen.composed(&mut atlas);
    screen.note_painted();

    let first_visit = started.elapsed();

    println!("first visit of a four area screen {:.1} µs", first_visit.as_secs_f64() * 1e6);
    assert!(first_visit < Duration::from_millis(5));

    Ok(())
}

#[test]
fn an_atlas_holds_the_printable_glyphs_of_the_default_text_size_before_any_event() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let prepared = atlas.prepared_glyph_count();

    assert_eq!(prepared, 95);

    atlas.measure_width_points("Object Mode: Edit {Vertex} ~ 0123", REFERENCE_DEFAULT_TEXT_POINTS);

    assert_eq!(atlas.prepared_glyph_count(), prepared);

    Ok(())
}

fn whole_window_chrome() -> WindowChrome {
    WindowChrome { shows_top_bar: true, shows_inspector: true, shows_status_bar: true, ..WindowChrome::default() }
}

fn whole_window(atlas: &mut GlyphAtlas) -> InterfaceScreen {
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.set_chrome(whole_window_chrome());
    screen.adopt_workspace("layout", layout_tree(), true);
    screen.adopt_workspace("modeling", modeling_tree(), false);
    for workspace in ["modeling", "layout"] {
        screen.show(workspace, None);
        screen.composed(atlas);
        screen.note_painted();
    }

    screen
}

fn window_area_rect(screen: &InterfaceScreen, id: i64) -> Option<PointRect> {
    screen.window_areas().iter().find(|area| area.id == id).map(|area| area.frame)
}

#[test]
fn the_window_holds_its_bars_the_inspector_and_the_area_tree() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let screen = whole_window(&mut atlas);
    let chrome = whole_window_chrome();
    let top_bar = window_area_rect(&screen, TOP_BAR_AREA).ok_or("no top bar")?;
    let status_bar = window_area_rect(&screen, STATUS_BAR_AREA).ok_or("no status bar")?;

    assert_eq!(top_bar, PointRect::new(0.0, 0.0, WINDOW_WIDTH_POINTS, chrome.top_bar_height_points));
    assert_eq!(status_bar.max_y(), WINDOW_HEIGHT_POINTS);
    assert!(window_area_rect(&screen, INSPECTOR_OUTLINER_AREA).is_some());
    assert!(window_area_rect(&screen, INSPECTOR_PROPERTIES_AREA).is_some());

    let tree = screen.shown_screen().map(|shown| shown.placed_in()).ok_or("no screen")?;

    assert_eq!(tree.x, -SCREEN_EDGE_GROWTH_POINTS);
    assert_eq!(tree.y, chrome.top_bar_height_points - SCREEN_TOP_GROWTH_POINTS);
    assert_eq!(
        tree.max_x(),
        WINDOW_WIDTH_POINTS + SCREEN_EDGE_GROWTH_POINTS - chrome.inspector_width_points - AREA_GAP_POINTS
    );
    assert_eq!(tree.max_y(), WINDOW_HEIGHT_POINTS - chrome.status_bar_height_points + AREA_GAP_POINTS / 2.0);

    Ok(())
}

#[test]
fn a_workspace_without_the_inspector_gives_the_area_tree_its_width() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = whole_window(&mut atlas);

    screen.show("modeling", None);

    let tree = screen.shown_screen().map(|shown| shown.placed_in()).ok_or("no screen")?;

    assert_eq!(tree.max_x(), WINDOW_WIDTH_POINTS + SCREEN_EDGE_GROWTH_POINTS);
    assert!(window_area_rect(&screen, INSPECTOR_PROPERTIES_AREA).is_none());
    assert!(window_area_rect(&screen, TOP_BAR_AREA).is_some());

    Ok(())
}

#[test]
fn dragging_the_inspector_edge_widens_the_inspector() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = whole_window(&mut atlas);
    let modifiers = KeyModifiers::default();
    let edge_x = WINDOW_WIDTH_POINTS + SCREEN_EDGE_GROWTH_POINTS
        - whole_window_chrome().inspector_width_points
        - AREA_GAP_POINTS;
    let start = RegionPoint { x: edge_x, y: 400.0 };
    let end = RegionPoint { x: edge_x - 60.0, y: 400.0 };

    assert_eq!(screen.hit_owner(start), ScreenHitOwner::Screen);
    screen.respond(&RegionEvent::PointerPressed {
        point: start,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    });

    let released =
        screen.respond(&RegionEvent::PointerReleased { point: end, button: LogicalPointerButton::Primary, modifiers });
    let moved = released.window_edge.ok_or("no edge move")?;

    assert_eq!(moved.edge, WindowEdge::Inspector);
    assert!((moved.inspector_width_points - (whole_window_chrome().inspector_width_points + 60.0)).abs() < 1e-3);
    assert!(moved.finished && released.areas_moved);

    Ok(())
}

#[test]
fn a_whole_window_switch_takes_under_two_milliseconds() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = whole_window(&mut atlas);
    let median = median_switch(&mut screen, &mut atlas, ["layout", "modeling"]);

    println!("whole window layout and modeling switch median {:.1} µs", median.as_secs_f64() * 1e6);
    assert!(median < Duration::from_millis(2));

    Ok(())
}

fn sidebar_window(atlas: &mut GlyphAtlas) -> InterfaceScreen {
    let mut screen = whole_window(atlas);

    screen.set_chrome(WindowChrome { shows_sidebar: true, ..whole_window_chrome() });

    screen
}

#[test]
fn the_workspace_sidebar_takes_the_left_column_below_the_top_bar() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let screen = sidebar_window(&mut atlas);
    let chrome = whole_window_chrome();
    let sidebar = window_area_rect(&screen, WORKSPACE_SIDEBAR_AREA).ok_or("no sidebar")?;
    let tree = screen.shown_screen().map(|shown| shown.placed_in()).ok_or("no screen")?;
    let family =
        screen.window_areas().iter().find(|area| area.id == WORKSPACE_SIDEBAR_AREA).map(|area| area.region().family());

    assert_eq!(
        sidebar,
        PointRect::new(
            0.0,
            chrome.top_bar_height_points,
            chrome.sidebar_width_points,
            WINDOW_HEIGHT_POINTS - chrome.top_bar_height_points - chrome.status_bar_height_points,
        )
    );
    assert_eq!(family, Some(AreaFamily::WorkspaceSidebar));
    assert_eq!(tree.x, chrome.sidebar_width_points);
    assert_eq!(
        tree.max_x(),
        WINDOW_WIDTH_POINTS + SCREEN_EDGE_GROWTH_POINTS - chrome.inspector_width_points - AREA_GAP_POINTS
    );
    assert!(window_area_rect(&whole_window(&mut atlas), WORKSPACE_SIDEBAR_AREA).is_none());

    Ok(())
}

#[test]
fn dragging_the_sidebar_edge_resizes_it_within_its_bounds() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = sidebar_window(&mut atlas);
    let chrome = whole_window_chrome();
    let modifiers = KeyModifiers::default();
    let start = RegionPoint { x: chrome.sidebar_width_points, y: 400.0 };

    assert_eq!(screen.hit_owner(start), ScreenHitOwner::Screen);
    screen.respond(&RegionEvent::PointerPressed {
        point: start,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    });

    let widened = screen.respond(&RegionEvent::PointerMoved { point: RegionPoint { x: 250.0, y: 400.0 }, modifiers });
    let moved = widened.window_edge.ok_or("no edge move")?;

    assert_eq!(moved.edge, WindowEdge::Sidebar);
    assert!((moved.sidebar_width_points - 250.0).abs() < 1e-3);
    assert!(!moved.finished);

    let released = screen.respond(&RegionEvent::PointerReleased {
        point: RegionPoint { x: 900.0, y: 400.0 },
        button: LogicalPointerButton::Primary,
        modifiers,
    });
    let clamped = released.window_edge.ok_or("no edge release")?;

    assert!((clamped.sidebar_width_points - chrome.widest_sidebar_points).abs() < 1e-3);
    assert!(clamped.finished);
    assert_eq!(screen.shown_screen().map(|shown| shown.placed_in().x), Some(chrome.widest_sidebar_points));

    Ok(())
}

fn shelf_named(shelf: &str) -> AssetShelfSpec {
    AssetShelfSpec {
        entries: Vec::new(),
        catalogs: vec!["Creative".to_owned()],
        libraries: Vec::new(),
        library: "all".to_owned(),
        hidden_catalogs: Vec::new(),
        tab: String::new(),
        preview_points: 48.0,
        shows_names: true,
        chosen: None,
        width_points: 0.0,
        height_points: 0.0,
        docked: true,
        shelf: Some(shelf.to_owned()),
    }
}

#[test]
fn the_compositor_docks_its_own_shelf_beside_the_viewport_shelf() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let tree = split(
        3,
        SplitDirection::Stacked,
        0.5,
        area(1, ScreenEditor::Viewport),
        area(2, ScreenEditor::Nodes { kind: NodeEditorKind::Compositor }),
    );
    let mut screen = shown_screen(&[("compositing", tree)], &mut atlas);

    screen.set_compositor_shelf(Some(shelf_named("compositor")));

    let compositor_revision = screen.area_mut(2).and_then(|found| found.dock.as_ref().map(|dock| dock.revision()));

    assert!(compositor_revision.is_some());
    assert!(screen.area_mut(1).is_some_and(|found| found.dock.is_none()));

    screen.set_asset_shelf(Some(shelf_named("brush_sculpt")));

    assert!(screen.area_mut(1).is_some_and(|found| found.dock.is_some()));
    assert_eq!(
        screen.area_mut(2).and_then(|found| found.dock.as_ref().map(|dock| dock.revision())),
        compositor_revision
    );

    Ok(())
}

fn adopt_image_snapshot(screen: &mut InterfaceScreen, area_id: i64, snapshot: ImageEditorSnapshot) {
    if let Some(region) = screen.area_mut(area_id).and_then(|found| found.typed_region_mut::<ImageEditorRegion>()) {
        region.adopt(snapshot);
    }
}

#[test]
fn an_image_editor_painting_textures_docks_the_brush_shelf() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let tree = split(
        3,
        SplitDirection::SideBySide,
        0.5,
        area(1, ScreenEditor::Image { uv: false }),
        area(2, ScreenEditor::Viewport),
    );
    let mut screen = shown_screen(&[("texture-paint", tree)], &mut atlas);

    screen.set_asset_shelf(Some(shelf_named("brush_texture_paint")));

    assert!(screen.area_mut(2).is_some_and(|found| found.dock.is_some()));
    assert!(screen.area_mut(1).is_some_and(|found| found.dock.is_none()));

    adopt_image_snapshot(
        &mut screen,
        1,
        ImageEditorSnapshot { in_texture_paint: true, ..ImageEditorSnapshot::default() },
    );

    assert!(screen.sync_docks());
    assert!(screen.area_mut(1).is_some_and(|found| found.dock.is_some()));

    adopt_image_snapshot(&mut screen, 1, ImageEditorSnapshot::default());

    assert!(screen.sync_docks(), "leaving texture paint starts the shelf fading out");

    for _ in 0..DOCK_BLEND_STEPS {
        screen.step_region_blend();
        screen.sync_docks();
    }

    assert!(
        screen.area_mut(1).is_some_and(|found| found.dock.is_none()),
        "the shelf is gone once it has finished fading, not the instant the mode changes"
    );

    Ok(())
}

#[test]
fn switching_from_a_paint_workspace_to_shading_leaves_no_brush_shelf_docked() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(
        &[
            ("texture-paint", area(1, ScreenEditor::Viewport)),
            ("shading", area(2, ScreenEditor::Viewport)),
        ],
        &mut atlas,
    );

    assert!(screen.show("texture-paint", None));

    screen.set_asset_shelf(Some(shelf_named("brush_texture_paint")));
    assert!(screen.area_mut(1).is_some_and(|found| found.dock.is_some()));

    assert!(screen.show("shading", None));
    assert!(
        screen.area_mut(2).is_some_and(|found| found.dock.is_none()),
        "switching to Shading must not carry over the previous workspace's brush shelf"
    );

    screen.set_asset_shelf(None);
    assert!(screen.area_mut(2).is_some_and(|found| found.dock.is_none()));

    Ok(())
}

fn holds_dialog(screen: &mut InterfaceScreen, area_id: i64) -> bool {
    screen.area_mut(area_id).is_some_and(|found| found.region().holds_dialog())
}

#[test]
fn an_open_dialog_takes_every_key_and_blocks_the_other_areas() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let tree = split(
        3,
        SplitDirection::SideBySide,
        0.5,
        area(1, ScreenEditor::Image { uv: false }),
        area(2, ScreenEditor::Viewport),
    );
    let mut screen = shown_screen(&[("compositing", tree)], &mut atlas);

    if let Some(region) = screen.area_mut(1).and_then(|found| found.typed_region_mut::<ImageEditorRegion>()) {
        region.apply_menu_item(ImageMenuItem::ImageNew);
    }

    let viewport = screen.area_mut(2).map(|found| found.content).ok_or("no viewport")?;
    let in_viewport = RegionPoint { x: viewport.x + 0.5 * viewport.width, y: viewport.y + 0.5 * viewport.height };
    let modifiers = KeyModifiers::default();

    assert!(holds_dialog(&mut screen, 1));
    assert_eq!(screen.dialog_area(), Some(1));
    assert_eq!(screen.hit_owner(in_viewport), ScreenHitOwner::Screen);

    let pressed = screen.respond(&RegionEvent::PointerPressed {
        point: in_viewport,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    });

    screen.respond(&RegionEvent::PointerReleased {
        point: in_viewport,
        button: LogicalPointerButton::Primary,
        modifiers,
    });

    assert!(!pressed.redraw && holds_dialog(&mut screen, 1), "a press outside the dialog is swallowed");

    screen.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers });

    assert!(!holds_dialog(&mut screen, 1), "Escape reaches the dialog wherever focus was");
    assert_eq!(screen.dialog_area(), None);

    Ok(())
}

#[test]
fn a_tab_pressed_on_the_compositor_shelf_shows_only_its_catalog() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let tree = split(
        3,
        SplitDirection::Stacked,
        0.5,
        area(1, ScreenEditor::Viewport),
        area(2, ScreenEditor::Nodes { kind: NodeEditorKind::Compositor }),
    );
    let mut screen = shown_screen(&[("compositing", tree)], &mut atlas);
    let entry = |name: &str, catalog: &str| ShelfEntry {
        name: name.to_owned(),
        icon: "NODETREE".to_owned(),
        catalog: catalog.to_owned(),
        picture: None,
        enabled: true,
        tooltip: None,
        drag_payload: Some(format!("nodes/{name}")),
    };
    let shelf = AssetShelfSpec {
        entries: vec![entry("Sepia", "Creative"), entry("Retime", "Utilities")],
        catalogs: vec!["Creative".to_owned(), "Utilities".to_owned()],
        ..shelf_named("compositor")
    };

    screen.set_compositor_shelf(Some(shelf));
    screen.composed(&mut atlas);

    let dock_targets = |screen: &InterfaceScreen| -> Vec<HitTarget> {
        screen.every_shown_area().find(|found| found.id == 2).map(|found| found.targets()).unwrap_or_default()
    };
    let tab = dock_targets(&screen).into_iter().find(|target| target.control_id == "tab.Creative").ok_or("no tab")?;
    let centre = RegionPoint { x: tab.rect.x + 0.5 * tab.rect.width, y: tab.rect.y + 0.5 * tab.rect.height };
    let modifiers = KeyModifiers::default();

    screen.respond(&RegionEvent::PointerMoved { point: centre, modifiers });
    screen.respond(&RegionEvent::PointerPressed {
        point: centre,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    });
    screen.respond(&RegionEvent::PointerReleased { point: centre, button: LogicalPointerButton::Primary, modifiers });
    screen.composed(&mut atlas);

    let shown: Vec<String> = dock_targets(&screen).into_iter().map(|target| target.control_id).collect();

    assert!(shown.contains(&"Sepia".to_owned()) && !shown.contains(&"Retime".to_owned()), "{shown:?}");

    Ok(())
}

#[test]
fn every_press_and_key_reports_the_area_and_control_it_reached_or_why_it_stopped() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let tree = split(
        3,
        SplitDirection::SideBySide,
        0.5,
        area(1, ScreenEditor::Image { uv: false }),
        area(2, ScreenEditor::Nodes { kind: NodeEditorKind::Compositor }),
    );
    let mut screen = shown_screen(&[("compositing", tree)], &mut atlas);
    let modifiers = KeyModifiers::default();
    let key = RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers };
    let pressed_at = |point: RegionPoint| RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    };

    assert_eq!(screen.route_of(&key).and_then(|route| route.stop), Some(RouteStop::NoFocusedArea));

    let nodes = screen.area_mut(2).map(|found| found.content).ok_or("no node area")?;
    let view_menu = screen
        .every_shown_area()
        .find(|found| found.id == 2)
        .map(|found| found.targets())
        .unwrap_or_default()
        .into_iter()
        .find(|target| target.control_id == "menu.editor_type")
        .ok_or("no Editor Type")?;
    let on_view = RegionPoint {
        x: view_menu.rect.x + 0.5 * view_menu.rect.width,
        y: view_menu.rect.y + 0.5 * view_menu.rect.height,
    };
    let reached = screen.respond(&pressed_at(on_view)).route.ok_or("no route")?;

    assert_eq!((reached.area, reached.control.as_deref(), reached.stop), (Some(2), Some("menu.editor_type"), None));
    screen.respond(&RegionEvent::PointerReleased { point: on_view, button: LogicalPointerButton::Primary, modifiers });

    if let Some(region) = screen.area_mut(1).and_then(|found| found.typed_region_mut::<ImageEditorRegion>()) {
        region.apply_menu_item(ImageMenuItem::ImageNew);
    }

    let in_nodes = RegionPoint { x: nodes.x + 0.5 * nodes.width, y: nodes.y + 0.5 * nodes.height };

    assert_eq!(
        screen.respond(&pressed_at(in_nodes)).route.and_then(|route| route.stop),
        Some(RouteStop::BlockedByDialog { dialog_area: 1 })
    );
    assert_eq!(screen.route_of(&key).and_then(|route| route.area), Some(1));

    Ok(())
}

#[test]
fn an_areas_controls_are_clipped_to_the_area_so_they_do_not_reach_its_neighbour() {
    let frame = PointRect::new(100.0, 50.0, 80.0, 20.0);
    let inside = HitTarget {
        rect: PointRect::new(4.0, 2.0, 20.0, 10.0),
        widget: WidgetId(1),
        kind: WidgetKind::Button,
        control_id: "inside".to_owned(),
        tooltip: None,
        action: HitAction::RunOperator { operation: PressedOperation::Menu { menu: "inside".to_owned() } },
        enabled: true,
        ..HitTarget::default()
    };
    let wider = HitTarget {
        rect: PointRect::new(60.0, 2.0, 60.0, 10.0),
        control_id: "wider".to_owned(),
        action: HitAction::RunOperator { operation: PressedOperation::Menu { menu: "wider".to_owned() } },
        ..inside.clone()
    };
    let beyond = HitTarget {
        rect: PointRect::new(100.0, 2.0, 20.0, 10.0),
        control_id: "beyond".to_owned(),
        action: HitAction::RunOperator { operation: PressedOperation::Menu { menu: "beyond".to_owned() } },
        ..inside.clone()
    };
    let clipped = translated_targets(&[inside, wider, beyond], frame);
    let named: Vec<&str> = clipped.iter().map(|target| target.control_id.as_str()).collect();

    assert_eq!(named, vec!["inside", "wider"]);
    assert_eq!(clipped[1].rect.max_x(), frame.max_x());
}

#[test]
fn hovering_a_neighbouring_menu_switches_the_open_menu_to_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let screen = shown_screen(&[("layout", layout_tree())], &mut atlas);
    let mut menus: Vec<HitTarget> = screen
        .shown_areas()
        .iter()
        .flat_map(|area| area.targets())
        .filter(|target| target.kind == WidgetKind::Menu && target.enabled)
        .collect();

    menus.sort_by(|one, other| one.rect.x.total_cmp(&other.rect.x));

    let (open, neighbour) = menus
        .windows(2)
        .map(|pair| (pair[0].clone(), pair[1].clone()))
        .find(|(one, other)| one.rect.y == other.rect.y && other.rect.width > 24.0)
        .ok_or("no two menu controls side by side")?;
    let viewport = screen
        .shown_areas()
        .iter()
        .find(|area| area.region().family() == AreaFamily::Viewport)
        .map(|area| area.content)
        .ok_or("no viewport area")?;
    let open_menu = OpenMenu { anchor: open.rect, width_points: open.rect.width, opening: MenuOpening::Downwards };
    let middle = RegionPoint {
        x: neighbour.rect.x + neighbour.rect.width / 2.0,
        y: neighbour.rect.y + neighbour.rect.height / 2.0,
    };
    let just_entered = RegionPoint { x: neighbour.rect.x + 1.0, y: middle.y };
    let in_viewport = RegionPoint { x: viewport.x + viewport.width / 2.0, y: viewport.y + viewport.height / 2.0 };

    assert_eq!(
        screen.menu_to_switch_to(&open_menu, middle).as_deref(),
        Some(neighbour.control_id.as_str()),
        "hovering a neighbouring menu switches the open menu to it"
    );
    assert_eq!(
        screen.menu_to_switch_to(&open_menu, just_entered),
        None,
        "inside the safety band beside the open menu nothing switches"
    );
    assert_eq!(
        screen.menu_to_switch_to(&open_menu, in_viewport),
        None,
        "the viewport is no menu control, so the open menu stays"
    );
    assert_eq!(
        screen.menu_to_switch_to(&OpenMenu { width_points: 601.0, ..open_menu }, middle),
        None,
        "a menu wider than six hundred points never switches to a neighbour"
    );
    assert_eq!(
        screen
            .menu_to_switch_to(&OpenMenu { anchor: PointRect::new(middle.x, middle.y, 1.0, 1.0), ..open_menu }, middle),
        None,
        "a popup opened from no menu control, such as a context menu, is never switched away"
    );

    Ok(())
}

#[test]
fn a_key_reaches_the_area_under_the_pointer_not_the_one_last_pressed() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let tree = split(
        3,
        SplitDirection::SideBySide,
        0.5,
        area(1, ScreenEditor::Image { uv: false }),
        area(2, ScreenEditor::Nodes { kind: NodeEditorKind::Compositor }),
    );
    let mut screen = shown_screen(&[("compositing", tree)], &mut atlas);
    let modifiers = KeyModifiers::default();
    let key = RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers };
    let centre_of = |id: i64, screen: &mut InterfaceScreen| {
        screen
            .area_mut(id)
            .map(|found| RegionPoint { x: found.content.x + 4.0, y: found.content.y + 4.0 })
            .ok_or("no area")
    };

    let in_nodes = centre_of(2, &mut screen)?;
    let in_image = centre_of(1, &mut screen)?;

    screen.respond(&RegionEvent::PointerPressed {
        point: in_nodes,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    });
    screen.respond(&RegionEvent::PointerReleased { point: in_nodes, button: LogicalPointerButton::Primary, modifiers });
    screen.respond(&RegionEvent::PointerMoved { point: in_image, modifiers });

    let reached = screen.route_of(&key).ok_or("no route")?;

    assert_eq!(reached.area, Some(1), "the key went to the last area pressed instead of the hovered one");
    assert!(screen.focus_passes_through(), "a press latched focus and stopped every keymap");

    Ok(())
}
