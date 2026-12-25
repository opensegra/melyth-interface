use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{CursorShape, KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
use melyth_interface::screen::screen_reply::ScreenHitOwner;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const PIXELS_PER_POINT: f32 = 2.0;
const VIEWPORT_AREA: i64 = 1;
const DRAG_POINTS: f32 = 60.0;
const OPEN_VIEWPORT_POINT: RegionPoint = RegionPoint { x: 640.0, y: 350.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn layout_screen(atlas: &mut GlyphAtlas) -> InterfaceScreen {
    let tree = ScreenAreaTree::Split {
        id: 4,
        direction: SplitDirection::Stacked,
        fraction: 0.9,
        first: Box::new(ScreenAreaTree::Area { id: VIEWPORT_AREA, editor: ScreenEditor::Viewport }),
        second: Box::new(ScreenAreaTree::Area { id: 2, editor: ScreenEditor::Timeline }),
    };
    let mut screen = InterfaceScreen::new(1280.0, 720.0, PIXELS_PER_POINT);

    screen.show("layout", Some(tree));
    screen.composed(atlas);
    screen.note_painted();

    screen
}

fn sidebar_rect(screen: &InterfaceScreen) -> Option<PointRect> {
    screen
        .shown_areas()
        .iter()
        .find(|area| area.id == VIEWPORT_AREA)?
        .placed_regions()
        .iter()
        .find(|placed| placed.region == RegionType::Ui)?
        .rect
}

#[test]
fn dragging_the_viewport_sidebar_edge_resizes_the_sidebar_and_never_reaches_the_viewport() -> TestOutcome {
    let mut atlas = GlyphAtlas::new(&std::fs::read(SYSTEM_FONT_PATH)?, PIXELS_PER_POINT)?;
    let mut screen = layout_screen(&mut atlas);

    assert!(screen.toggle_area_region(VIEWPORT_AREA, RegionType::Ui));
    screen.composed(&mut atlas);

    let before = sidebar_rect(&screen).ok_or("the sidebar is not shown")?;
    let modifiers = KeyModifiers::default();
    let edge = RegionPoint { x: before.x + 1.0, y: before.y + before.height / 2.0 };
    let dragged = RegionPoint { x: edge.x - DRAG_POINTS, y: edge.y };

    assert_eq!(screen.hit_owner(edge), ScreenHitOwner::Screen);

    let hovered = screen.respond(&RegionEvent::PointerMoved { point: edge, modifiers });

    assert_eq!(hovered.cursor, CursorShape::HorizontalResize);

    screen.respond(&RegionEvent::PointerPressed {
        point: edge,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    });
    screen.respond(&RegionEvent::PointerMoved { point: dragged, modifiers });
    screen.respond(&RegionEvent::PointerReleased { point: dragged, button: LogicalPointerButton::Primary, modifiers });
    screen.composed(&mut atlas);

    let after = sidebar_rect(&screen).ok_or("the sidebar was hidden by the drag")?;

    assert!(
        (after.width - before.width - DRAG_POINTS).abs() <= 1.0,
        "the sidebar went from {} to {} points wide",
        before.width,
        after.width
    );

    Ok(())
}

fn toolbar_rect(screen: &InterfaceScreen) -> Option<PointRect> {
    screen
        .shown_areas()
        .iter()
        .find(|area| area.id == VIEWPORT_AREA)?
        .placed_regions()
        .iter()
        .find(|placed| placed.region == RegionType::Tools)?
        .rect
}

#[test]
fn dragging_the_toolbar_edge_from_just_inside_resizes_the_toolbar_and_never_reaches_the_viewport() -> TestOutcome {
    let mut atlas = GlyphAtlas::new(&std::fs::read(SYSTEM_FONT_PATH)?, PIXELS_PER_POINT)?;
    let mut screen = layout_screen(&mut atlas);
    let before = toolbar_rect(&screen).ok_or("the toolbar is not shown")?;
    let modifiers = KeyModifiers::default();
    let edge = RegionPoint {
        x: before.max_x() - 1.0 / PIXELS_PER_POINT - 2.0 / PIXELS_PER_POINT,
        y: before.y + before.height / 2.0,
    };
    let dragged = RegionPoint { x: edge.x + 34.0, y: edge.y };

    assert_eq!(screen.hit_owner(edge), ScreenHitOwner::Screen);

    screen.respond(&RegionEvent::PointerMoved { point: OPEN_VIEWPORT_POINT, modifiers });
    screen.respond(&RegionEvent::PointerMoved { point: edge, modifiers });
    screen.respond(&RegionEvent::PointerPressed {
        point: edge,
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    });
    assert!(!screen.passes_through_at(edge), "a region being resized keeps the press from the viewport's tools");
    screen.respond(&RegionEvent::PointerMoved { point: dragged, modifiers });
    screen.respond(&RegionEvent::PointerReleased { point: dragged, button: LogicalPointerButton::Primary, modifiers });
    screen.composed(&mut atlas);

    let after = toolbar_rect(&screen).ok_or("the toolbar was hidden by the drag")?;

    assert!(after.width > before.width, "the toolbar went from {} to {} points wide", before.width, after.width);

    Ok(())
}

#[test]
fn a_press_in_the_open_viewport_still_reaches_its_tools() -> TestOutcome {
    let mut atlas = GlyphAtlas::new(&std::fs::read(SYSTEM_FONT_PATH)?, PIXELS_PER_POINT)?;
    let mut screen = layout_screen(&mut atlas);

    screen.respond(&RegionEvent::PointerMoved { point: OPEN_VIEWPORT_POINT, modifiers: KeyModifiers::default() });

    assert!(screen.passes_through_at(OPEN_VIEWPORT_POINT));

    Ok(())
}
