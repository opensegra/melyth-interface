use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};
use melyth_interface::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use melyth_interface::viewport_chrome::default_tool::{DefaultToolContext, SELECT_BOX_TITLE, SELECT_TEXT_TITLE};
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WINDOW_WIDTH_POINTS: f32 = 1512.0;
const WINDOW_HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;
const VIEWPORT_AREA: i64 = 1;
const KNIFE: &str = "Knife";
const BOX_MASK: &str = "Box Mask";

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?)
}

fn shown_viewport(atlas: &mut GlyphAtlas) -> InterfaceScreen {
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.show("full", Some(ScreenAreaTree::Area { id: VIEWPORT_AREA, editor: ScreenEditor::Viewport }));
    screen.composed(atlas);

    screen
}

fn focus_viewport(screen: &mut InterfaceScreen) -> TestOutcome {
    let rect = screen.area_mut(VIEWPORT_AREA).map(|found| found.content).ok_or("no viewport area")?;
    let point = RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height };
    let modifiers = KeyModifiers::default();

    screen.respond(&RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, clicks: 1 });
    screen.respond(&RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers });

    Ok(())
}

fn enter_mode(screen: &mut InterfaceScreen, mode: ChromeMode) -> TestOutcome {
    screen.set_tool_context(DefaultToolContext { mode, object_kind: None });

    let area = screen.area_mut(VIEWPORT_AREA).ok_or("no viewport area")?;

    match area.typed_region_mut::<ViewportChromeRegion>() {
        Some(chrome) => chrome.adopt(ViewportChromeSnapshot::of_mode(mode, None)),
        None => return Err("the viewport area is not holding the viewport chrome".into()),
    }

    Ok(())
}

#[test]
fn a_tool_picked_in_one_mode_does_not_outlive_a_change_to_another() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_viewport(&mut atlas);

    focus_viewport(&mut screen)?;
    enter_mode(&mut screen, ChromeMode::Edit)?;
    screen.set_active_tool(Some(KNIFE.to_owned()));

    assert_eq!(screen.active_tool(), Some(KNIFE), "the knife is the Edit Mode tool that was just picked");

    enter_mode(&mut screen, ChromeMode::Object)?;

    assert_eq!(
        screen.active_tool(),
        Some(SELECT_BOX_TITLE),
        "the reference keys bToolRef by bToolKey {{space_type, mode}} and fills an empty key with \
         toolsystem_default_tool, so Object Mode shows Select Box, not the knife \
         (blender/source/blender/windowmanager/intern/wm_toolsystem.cc:1109-1153, :1158-1171, :124-140)"
    );
    assert_eq!(
        screen.active_tools_of_shown_editors().get(&AreaFamily::Viewport).map(String::as_str),
        Some(SELECT_BOX_TITLE),
        "and the viewport hands out that default"
    );

    enter_mode(&mut screen, ChromeMode::Edit)?;

    assert_eq!(
        screen.active_tool(),
        Some(KNIFE),
        "returning to the mode re-arms its own toolref, which toolsystem_reinit_ensure_toolref leaves untouched \
         (wm_toolsystem.cc:1158-1171)"
    );

    Ok(())
}

#[test]
fn every_mode_holds_an_active_tool_of_its_own() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_viewport(&mut atlas);

    focus_viewport(&mut screen)?;
    enter_mode(&mut screen, ChromeMode::Edit)?;
    screen.set_active_tool(Some(KNIFE.to_owned()));
    enter_mode(&mut screen, ChromeMode::Sculpt)?;
    screen.set_active_tool(Some(BOX_MASK.to_owned()));

    assert_eq!(screen.active_tool(), Some(BOX_MASK), "sculpt mode holds the tool picked in it");

    enter_mode(&mut screen, ChromeMode::Edit)?;

    assert_eq!(
        screen.active_tool(),
        Some(KNIFE),
        "and Edit Mode still holds the knife: one toolref per (workspace, space type, mode) \
         (blender/source/blender/windowmanager/intern/wm_toolsystem.cc:124-140)"
    );

    Ok(())
}

#[test]
fn the_tool_follows_the_context_mode_even_with_no_three_d_view_on_screen() {
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.show(
        "full",
        Some(ScreenAreaTree::Area {
            id: VIEWPORT_AREA,
            editor: ScreenEditor::Outliner { display: "VIEW_LAYER".to_owned() },
        }),
    );
    screen.set_tool_context(DefaultToolContext { mode: ChromeMode::Edit, object_kind: Some(ChromeObjectKind::Text) });

    assert_eq!(
        screen.active_tool_of(AreaFamily::Viewport),
        Some(SELECT_TEXT_TITLE),
        "Font Edit Mode's default is Select Text (wm_toolsystem.cc:1130-1131), and the workspace holds it \
         whether or not a 3D view is shown"
    );

    screen.set_tool_context(DefaultToolContext { mode: ChromeMode::Sculpt, object_kind: Some(ChromeObjectKind::Mesh) });

    assert_eq!(
        screen.active_tool_of(AreaFamily::Viewport),
        Some("Brush"),
        "a paint or sculpt mode's default is the brush"
    );
}

#[test]
fn a_new_project_starts_from_the_default_tools() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_viewport(&mut atlas);

    focus_viewport(&mut screen)?;
    enter_mode(&mut screen, ChromeMode::Object)?;
    screen.set_active_tool(Some("Select Lasso".to_owned()));
    screen.forget_tools_of_an_earlier_project(0);

    assert_eq!(screen.active_tool(), Some("Select Lasso"), "the same project keeps the chosen tool");

    screen.forget_tools_of_an_earlier_project(1);

    assert_eq!(
        screen.active_tool(),
        Some(SELECT_BOX_TITLE),
        "wm.read_homefile replaces the workspaces, so a new project starts from each mode's default tool"
    );

    Ok(())
}
