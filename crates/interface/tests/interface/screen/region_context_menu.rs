use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::menu_choice::ChoiceMenuOperation;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::header_side::HeaderSide;
use melyth_interface::layout::region_frame::{RegionAlignment, RegionType};
use melyth_interface::popup::menu_list_spec::MenuListSpec;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::region::navigation_chrome::EditorFrames;
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface::region::properties_navigation::PropertiesNavigation;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::melyth_screen_commands::reference_menu_asked_by_operator;
use melyth_interface::screen::part_region::typed_part;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const PIXELS_PER_POINT: f32 = 2.0;
const VIEWPORT_AREA: i64 = 1;
const TIMELINE_AREA: i64 = 2;
const PROPERTIES_AREA: i64 = 4;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn painted(screen: &mut InterfaceScreen) -> TestOutcome {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?;

    screen.composed(&mut atlas);
    screen.note_painted();

    Ok(())
}

fn viewport_over_timeline() -> Result<InterfaceScreen, Box<dyn std::error::Error>> {
    let tree = ScreenAreaTree::Split {
        id: 3,
        direction: SplitDirection::Stacked,
        fraction: 0.7,
        first: Box::new(ScreenAreaTree::Area { id: VIEWPORT_AREA, editor: ScreenEditor::Viewport }),
        second: Box::new(ScreenAreaTree::Area { id: TIMELINE_AREA, editor: ScreenEditor::Timeline }),
    };
    let mut screen = InterfaceScreen::new(1280.0, 773.0, PIXELS_PER_POINT);

    screen.show("layout", Some(tree));
    painted(&mut screen)?;

    Ok(screen)
}

fn viewport_beside_properties() -> Result<InterfaceScreen, Box<dyn std::error::Error>> {
    let tree = ScreenAreaTree::Split {
        id: 3,
        direction: SplitDirection::SideBySide,
        fraction: 0.7,
        first: Box::new(ScreenAreaTree::Area { id: VIEWPORT_AREA, editor: ScreenEditor::Viewport }),
        second: Box::new(ScreenAreaTree::Area {
            id: PROPERTIES_AREA,
            editor: ScreenEditor::Properties { tab: "object".to_owned() },
        }),
    };
    let mut screen = InterfaceScreen::new(1280.0, 773.0, PIXELS_PER_POINT);

    screen.show("layout", Some(tree));
    painted(&mut screen)?;

    Ok(screen)
}

fn header_targets_in(screen: &InterfaceScreen, area_id: i64) -> Result<usize, String> {
    let area = screen.shown_area(area_id).ok_or("no area")?;
    let header = area
        .placed_regions()
        .iter()
        .find(|placed| placed.region == RegionType::Header)
        .and_then(|placed| placed.rect)
        .ok_or("no header rect")?;
    let targets = area.targets();
    let centre_of = |rect: PointRect| RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height };

    Ok(targets.iter().filter(|target| header.contains(centre_of(target.rect))).count())
}

fn empty_point_in(screen: &InterfaceScreen, area_id: i64, region: RegionType) -> Option<RegionPoint> {
    let area = screen.shown_area(area_id)?;
    let rect = area.placed_regions().iter().find(|placed| placed.region == region)?.rect?;
    let targets = area.targets();
    let y = rect.y + 0.5 * rect.height;

    (0..200)
        .map(|step| RegionPoint { x: rect.max_x() - 4.0 - 4.0 * step as f32, y })
        .filter(|point| rect.contains(*point))
        .find(|point| targets.iter().all(|target| !target.rect.contains(*point)))
}

fn right_clicked(screen: &mut InterfaceScreen, point: RegionPoint) -> Vec<RegionCommand> {
    let press = RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Secondary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    };

    screen.respond(&press).commands.into_iter().map(|command| command.command).collect()
}

fn menu_of(screen: &InterfaceScreen, area_id: i64, operation: &PressedOperation) -> Result<MenuListSpec, String> {
    let spec = reference_menu_asked_by_operator(screen, area_id, operation).ok_or("the region menu opened nothing")?;
    let PopupContent::MenuList(list) = spec.content else { return Err("not a menu list".to_owned()) };

    Ok(list)
}

fn chosen(list: &MenuListSpec, label: &str) -> Result<PressedOperation, String> {
    let row = list.rows.iter().find(|row| row.label == label).ok_or(format!("no {label} row"))?;

    match &row.operation {
        Some(ChoiceMenuOperation::Session(operation)) => Ok(operation.clone()),
        _ => Err(format!("{label} runs nothing")),
    }
}

#[test]
fn a_right_click_on_an_empty_header_opens_the_header_menu_with_the_area_s_items() -> TestOutcome {
    let mut screen = viewport_over_timeline()?;
    let point = empty_point_in(&screen, VIEWPORT_AREA, RegionType::Header).ok_or("no empty header spot")?;
    let commands = right_clicked(&mut screen, point);
    let operation = commands
        .iter()
        .find_map(|command| match command {
            RegionCommand::RunOperator { operation: found @ PressedOperation::RegionContextMenu { .. } } => {
                Some(found.clone())
            }
            _ => None,
        })
        .ok_or(format!("the right click asked for {commands:?}"))?;
    let list = menu_of(&screen, VIEWPORT_AREA, &operation)?;
    let labels: Vec<&str> = list.rows.iter().map(|row| row.label.as_str()).collect();

    assert_eq!(list.title.as_deref(), Some("Header"));
    assert_eq!(
        labels,
        [
            "Show Header",
            "Show Tool Settings",
            "Show Menus",
            "Flip to Bottom",
            "Move/Split Area",
            "Maximize Area",
            "Focus Mode",
            "Duplicate Area into New Window",
            "Close Area"
        ],
        "ED_screens_header_tools_menu_create, screen_ops.cc:6096"
    );
    assert_eq!(list.rows[0].checked, Some(true), "the header is shown");
    assert_eq!(list.rows[2].icon.as_deref(), Some("CHECKBOX_HLT"), "the menus are shown");
    assert!(list.rows[3].starts_group && list.rows[4].starts_group && list.rows[5].starts_group);
    assert_eq!(list.rows[8].icon.as_deref(), Some("X"));

    Ok(())
}

#[test]
fn the_header_menu_s_rows_hide_the_header_and_flip_it_in_their_own_area() -> TestOutcome {
    let mut screen = viewport_over_timeline()?;
    let opening =
        PressedOperation::RegionContextMenu { region: RegionType::Header, at: RegionPoint { x: 10.0, y: 10.0 } };
    let list = menu_of(&screen, TIMELINE_AREA, &opening)?;
    let flip = chosen(&list, "Flip to Bottom")?;

    assert_eq!(screen.ran_area_tree_operation(VIEWPORT_AREA, &flip), Some(true), "the row carries its own area");

    let timeline = screen.shown_area(TIMELINE_AREA).ok_or("no timeline")?;

    assert_eq!(timeline.region_alignment(RegionType::Header), Some(RegionAlignment::Bottom));
    assert!(
        screen.shown_area(VIEWPORT_AREA).ok_or("no viewport")?.region_alignment(RegionType::Header)
            == Some(RegionAlignment::Top)
    );

    let flipped = menu_of(&screen, TIMELINE_AREA, &opening)?;

    assert!(flipped.rows.iter().any(|row| row.label == "Flip to Top"), "a bottom header flips back to the top");

    let hide = chosen(&flipped, "Show Header")?;

    assert_eq!(screen.ran_area_tree_operation(VIEWPORT_AREA, &hide), Some(true));
    assert!(!screen.shown_area(TIMELINE_AREA).ok_or("no timeline")?.is_region_shown(RegionType::Header));
    assert_eq!(menu_of(&screen, TIMELINE_AREA, &opening)?.rows[0].checked, Some(false));

    Ok(())
}

#[test]
fn the_top_bar_s_header_menu_offers_only_show_menus() -> TestOutcome {
    use melyth_interface::screen::window_frames::{TOP_BAR_AREA, WindowChrome};

    let mut screen = viewport_over_timeline()?;

    screen.set_chrome(WindowChrome { shows_top_bar: true, ..WindowChrome::default() });
    painted(&mut screen)?;

    let opening =
        PressedOperation::RegionContextMenu { region: RegionType::Header, at: RegionPoint { x: 10.0, y: 10.0 } };
    let list = menu_of(&screen, TOP_BAR_AREA, &opening)?;
    let labels: Vec<&str> = list.rows.iter().map(|row| row.label.as_str()).collect();

    assert_eq!(labels, ["Show Menus"], "the top bar has no Show Header, flip or area items");

    Ok(())
}

#[test]
fn a_flipped_timeline_header_draws_its_controls_in_the_bottom_strip() -> TestOutcome {
    let mut screen = viewport_over_timeline()?;
    let before = header_targets_in(&screen, TIMELINE_AREA)?;
    let flip = PressedOperation::FlipRegion { region: RegionType::Header };

    assert!(before > 0, "the timeline header has controls");
    assert_eq!(screen.ran_area_tree_operation(TIMELINE_AREA, &flip), Some(true));
    painted(&mut screen)?;

    let after = header_targets_in(&screen, TIMELINE_AREA)?;
    let area = screen.shown_area(TIMELINE_AREA).ok_or("no timeline")?;
    let header =
        area.placed_regions().iter().find(|placed| placed.region == RegionType::Header).and_then(|placed| placed.rect);

    assert_eq!(after, before, "every header control follows the flipped header");
    assert!(header.is_some_and(|rect| rect.y > 0.0), "the header sits at the area's foot");

    Ok(())
}

#[test]
fn the_navigation_bar_menu_lists_every_tab_and_hides_the_one_unticked() -> TestOutcome {
    let mut screen = viewport_beside_properties()?;
    let opening =
        PressedOperation::RegionContextMenu { region: RegionType::NavigationBar, at: RegionPoint { x: 10.0, y: 60.0 } };
    let list = menu_of(&screen, PROPERTIES_AREA, &opening)?;
    let labels: Vec<&str> = list.rows.iter().map(|row| row.label.as_str()).collect();

    assert_eq!(list.title.as_deref(), Some("Navigation Bar"));
    assert_eq!(labels, ["Hide", "Flip to Right", "Visible Tabs"], "ED_buttons_navbar_menu, space_buttons.cc:194");

    let tabs = &list.rows[2].submenu;
    let titles: Vec<&str> = tabs.iter().map(|row| row.label.as_str()).collect();
    let expected: Vec<&str> = PropertiesTab::ALL_CASES.iter().map(|tab| tab.title()).collect();

    assert_eq!(titles, expected, "ED_buttons_visible_tabs_menu, space_buttons.cc:176");
    assert!(tabs.iter().all(|row| row.checked == Some(true)), "every tab starts visible");

    let render = tabs.iter().find(|row| row.label == "Render").ok_or("no Render row")?;
    let Some(ChoiceMenuOperation::Session(untick)) = &render.operation else {
        return Err("Render runs nothing".into());
    };

    assert_eq!(screen.ran_area_tree_operation(VIEWPORT_AREA, untick), Some(true), "the row carries its own area");

    let area = screen.shown_area(PROPERTIES_AREA).ok_or("no properties")?;
    let editor = typed_part::<PropertiesEditor>(area.region()).ok_or("not the properties editor")?;

    assert!(editor.shown_subject().hidden.contains(&PropertiesTab::Render), "the next refresh leaves Render out");
    assert_eq!(
        menu_of(&screen, PROPERTIES_AREA, &opening)?.rows[2]
            .submenu
            .iter()
            .find(|row| row.label == "Render")
            .and_then(|row| row.checked),
        Some(false)
    );

    Ok(())
}

#[test]
fn a_flipped_navigation_bar_and_header_move_the_properties_rail_and_header() -> TestOutcome {
    let mut screen = viewport_beside_properties()?;

    for region in [RegionType::NavigationBar, RegionType::Header] {
        let flip = PressedOperation::FlipRegion { region };

        assert_eq!(screen.ran_area_tree_operation(PROPERTIES_AREA, &flip), Some(true));
    }

    painted(&mut screen)?;

    let area = screen.shown_area(PROPERTIES_AREA).ok_or("no properties")?;
    let editor = typed_part::<PropertiesEditor>(area.region()).ok_or("not the properties editor")?;

    assert!(editor.rail_on_right(), "the rail follows the navigation bar to the right");
    assert_eq!(editor.header_side(), HeaderSide::Bottom);
    assert!(editor.shown_subject().rail_on_right);

    let navigation = PropertiesNavigation {
        groups: Vec::new(),
        rail_width_points: 29.0,
        context_height_points: 36.0,
        rail_on_right: true,
    };
    let frames = EditorFrames::of(Some(&navigation), HeaderSide::Bottom, 300.0, 400.0);

    assert_eq!((frames.header.y, frames.header.max_y()), (400.0 - frames.header.height, 400.0));
    assert_eq!((frames.rail.x, frames.rail.y), (271.0, 0.0));
    assert_eq!((frames.context_row.x, frames.content.max_y()), (0.0, frames.header.y));

    Ok(())
}

#[test]
fn a_right_click_on_a_header_button_adds_the_header_submenu_after_the_button_s_items() -> TestOutcome {
    let mut screen = viewport_over_timeline()?;
    let area = screen.shown_area(TIMELINE_AREA).ok_or("no timeline")?;
    let header = area
        .placed_regions()
        .iter()
        .find(|placed| placed.region == RegionType::Header)
        .and_then(|placed| placed.rect)
        .ok_or("no header rect")?;
    let button = area
        .targets()
        .iter()
        .map(|target| target.rect)
        .find(|rect| {
            rect.width > 0.0
                && header.contains(RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height })
        })
        .ok_or("the header has no button")?;
    let point = RegionPoint { x: button.x + 0.5 * button.width, y: button.y + 0.5 * button.height };
    let commands = right_clicked(&mut screen, point);
    let operation = commands
        .iter()
        .find_map(|command| match command {
            RegionCommand::RunOperator { operation: found @ PressedOperation::ButtonContextMenu { .. } } => {
                Some(found.clone())
            }
            _ => None,
        })
        .ok_or(format!("the right click asked for {commands:?}"))?;
    let list = menu_of(&screen, TIMELINE_AREA, &operation)?;
    let header_row = list.rows.iter().find(|row| row.label == "Header").ok_or("no Header submenu")?;
    let labels: Vec<&str> = header_row.submenu.iter().map(|row| row.label.as_str()).collect();

    assert_eq!(list.rows.last().map(|row| row.label.as_str()), Some("Header"), "interface_context_menu.cc:1309");
    assert_eq!(&labels[..3], ["Show Header", "Show Menus", "Flip to Bottom"]);

    Ok(())
}
