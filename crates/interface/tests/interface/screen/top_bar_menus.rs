use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::panels::header_menu::HeaderMenu;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::melyth_screen_commands::reference_menu_asked_by_operator;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};
use melyth_interface::screen::window_frames::{TOP_BAR_AREA, WindowChrome};
use melyth_interface::top_bar::top_bar_header_rows::TOP_BAR_EDITOR_MENUS;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WINDOW_WIDTH_POINTS: f32 = 1512.0;
const WINDOW_HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;
const RECORDED_MENUS: [(&str, &str); 6] = [
    ("TOPBAR_MT_blender", "Melyth"),
    ("TOPBAR_MT_file", "File"),
    ("TOPBAR_MT_edit", "Edit"),
    ("TOPBAR_MT_render", "Render"),
    ("TOPBAR_MT_window", "Window"),
    ("TOPBAR_MT_help", "Help"),
];

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn window_with_top_bar() -> Result<InterfaceScreen, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?;
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.set_chrome(WindowChrome { shows_top_bar: true, ..WindowChrome::default() });
    screen.adopt_workspace("layout", ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }, true);
    screen.show("layout", None);
    screen.composed(&mut atlas);
    screen.note_painted();

    Ok(screen)
}

#[test]
fn every_top_bar_menu_opens_its_recorded_menu_below_its_button() -> TestOutcome {
    let screen = window_with_top_bar()?;

    for (menu, title) in RECORDED_MENUS {
        let operation = PressedOperation::Menu { menu: menu.to_owned() };
        let spec = reference_menu_asked_by_operator(&screen, TOP_BAR_AREA, &operation)
            .ok_or_else(|| format!("{menu} opened nothing from the top bar"))?;
        let PopupContent::MenuList(list) = &spec.content else {
            return Err(format!("{menu} is not a menu list").into());
        };

        assert_eq!(list.title.as_deref(), Some(title), "{menu} carries its recorded title");
        assert!(!list.rows.is_empty(), "{menu} lists its recorded rows");
        assert!(spec.anchor.y < 30.0, "{menu} hangs from the top bar, anchor {:?}", spec.anchor);
    }

    Ok(())
}

#[test]
fn hiding_the_header_menus_collapses_them_into_one_menu_that_opens_each_of_them() -> TestOutcome {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?;
    let mut screen = window_with_top_bar()?;
    let toggle = PressedOperation::of_operator(OperatorId::SCREEN_HEADER_TOGGLE_MENUS);

    assert_eq!(screen.ran_area_tree_operation(TOP_BAR_AREA, &toggle), Some(true));

    screen.composed(&mut atlas);

    let area = screen.shown_area(TOP_BAR_AREA).ok_or("no top bar")?;
    let collapsed = area.target_with_control(&format!("menu.{TOP_BAR_EDITOR_MENUS}")).ok_or("no collapsed menu")?;
    let menus: Vec<HeaderMenu> =
        RECORDED_MENUS.iter().map(|(menu_id, title)| HeaderMenu::new(title, menu_id)).collect();
    let operation = PressedOperation::CollapsedMenus { editor_menus: TOP_BAR_EDITOR_MENUS.to_owned(), menus };
    let spec = reference_menu_asked_by_operator(&screen, TOP_BAR_AREA, &operation).ok_or("the menu opened nothing")?;
    let PopupContent::MenuList(list) = &spec.content else { return Err("not a menu list".into()) };

    let labels: Vec<&str> = list.rows.iter().map(|row| row.label.as_str()).collect();

    assert!(area.target_with_control("menu.TOPBAR_MT_file").is_none(), "File gives way to the collapsed menu");
    assert!(collapsed.rect.width > 0.0);
    assert_eq!(labels, ["Melyth", "File", "Edit", "Render", "Window", "Help"]);
    assert!(list.rows.iter().all(|row| !row.submenu.is_empty()), "each opens its recorded menu");
    assert_eq!(screen.ran_area_tree_operation(TOP_BAR_AREA, &toggle), Some(true));

    screen.composed(&mut atlas);

    let area = screen.shown_area(TOP_BAR_AREA).ok_or("no top bar")?;

    assert!(area.target_with_control("menu.TOPBAR_MT_file").is_some(), "showing the menus again draws them inline");

    Ok(())
}
