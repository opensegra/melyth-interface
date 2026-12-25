use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WINDOW_WIDTH_POINTS: f32 = 1512.0;
const WINDOW_HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;
const KNIFE: &str = "Knife";
const SELECT_BOX: &str = "Select Box";

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?)
}

fn workspace_tree() -> ScreenAreaTree {
    ScreenAreaTree::Split {
        id: 7,
        direction: SplitDirection::SideBySide,
        fraction: 0.6,
        first: Box::new(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }),
        second: Box::new(ScreenAreaTree::Area { id: 4, editor: ScreenEditor::Image { uv: false } }),
    }
}

fn tree_with_a_node_editor() -> ScreenAreaTree {
    ScreenAreaTree::Split {
        id: 7,
        direction: SplitDirection::SideBySide,
        fraction: 0.6,
        first: Box::new(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }),
        second: Box::new(ScreenAreaTree::Area { id: 4, editor: ScreenEditor::Nodes { kind: NodeEditorKind::Shader } }),
    }
}

fn shown_screen(atlas: &mut GlyphAtlas) -> InterfaceScreen {
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.show("full", Some(workspace_tree()));
    screen.composed(atlas);

    screen
}

fn press_in(screen: &mut InterfaceScreen, area_id: i64) -> TestOutcome {
    let rect = screen.area_mut(area_id).map(|found| found.content).ok_or("no such area")?;
    let point = RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height };
    let modifiers = KeyModifiers::default();

    screen.respond(&RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, clicks: 1 });
    screen.respond(&RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers });

    Ok(())
}

#[test]
fn each_editor_holds_its_own_active_tool_and_a_changed_editor_shows_none() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&mut atlas);

    press_in(&mut screen, 1)?;
    screen.set_active_tool(Some(KNIFE.to_owned()));

    assert_eq!(screen.active_tool(), Some(KNIFE));
    assert_eq!(screen.active_tool_of(AreaFamily::Viewport), Some(KNIFE));
    assert_eq!(screen.active_tool_of(AreaFamily::Image), None, "the image editor is not holding the viewport's tool");

    press_in(&mut screen, 4)?;

    assert_eq!(screen.active_tool(), None, "the focused image editor starts on no tool of its own");

    screen.set_active_tool(Some(SELECT_BOX.to_owned()));

    assert_eq!(screen.active_tool_of(AreaFamily::Image), Some(SELECT_BOX));
    assert_eq!(screen.active_tool_of(AreaFamily::Viewport), Some(KNIFE), "the viewport keeps the knife");

    let changed = screen.show("full", Some(tree_with_a_node_editor()));

    screen.composed(&mut atlas);
    press_in(&mut screen, 4)?;

    assert!(changed, "the area took the node editor");
    assert_eq!(screen.active_tool(), None, "the editor the area changed to shows no tool");
    assert_eq!(screen.active_tool_of(AreaFamily::Image), Some(SELECT_BOX), "and the image editor's tool is kept");

    Ok(())
}

#[test]
fn the_tool_of_every_shown_editor_is_handed_out_by_its_own_family() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&mut atlas);

    press_in(&mut screen, 1)?;
    screen.set_active_tool(Some(KNIFE.to_owned()));
    press_in(&mut screen, 4)?;
    screen.set_active_tool(Some(SELECT_BOX.to_owned()));

    let tools = screen.active_tools_of_shown_editors();

    assert_eq!(tools.get(&AreaFamily::Viewport).map(String::as_str), Some(KNIFE));
    assert_eq!(tools.get(&AreaFamily::Image).map(String::as_str), Some(SELECT_BOX));
    assert_eq!(tools.len(), 2, "no third editor was given a tool");

    Ok(())
}
