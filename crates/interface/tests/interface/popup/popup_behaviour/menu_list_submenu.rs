use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::hit_path::region_event::KeyModifiers;
use melyth_interface::popup::menu_list_region::{LIST_PADDING_POINTS, SUBMENU_OPEN_SECONDS, searched_menu_control};
use melyth_interface::popup::menu_list_spec::{MenuListSpec, MenuRow, MenuSearchStart, ROW_HEIGHT_POINTS};
use melyth_interface::popup::popup_geometry::PopupPlacement;
use melyth_interface::popup::popup_region::PopupRegion;
use melyth_interface::popup::popup_reply::{PickedValue, PopupId, StackReply};
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface_draw::draw_list::DrawItem;

use crate::support::{
    SCREEN_WIDTH_POINTS, TestOutcome, at, key, key_with, load_system_atlas, moved, open_in, pressed, spec_of,
    target_centre, ticked,
};

fn row(key: &str, label: &str) -> MenuRow {
    MenuRow { key: key.to_owned(), label: label.to_owned(), ..MenuRow::default() }
}

const SEARCHED_MENU: &str = "VIEW3D_MT_add";

fn add_menu() -> MenuListSpec {
    let mut cube = row(OperatorId::MESH_PRIMITIVE_CUBE_ADD.idname(), "Cube");
    let mut sphere = row(OperatorId::MESH_PRIMITIVE_UV_SPHERE_ADD.idname(), "UV Sphere");
    let mut monkey = row(OperatorId::MESH_PRIMITIVE_MONKEY_ADD.idname(), "Monkey");
    let mut mesh = row("menu.mesh", "Mesh");
    let mut grease = row(OperatorId::OBJECT_GREASE_PENCIL_ADD.idname(), "Grease Pencil");
    let mut empty = row(OperatorId::OBJECT_EMPTY_ADD.idname(), "Empty");
    let mut heading = row("heading", "Add");

    cube.icon = Some("cube".to_owned());
    sphere.shortcut = Some("⇧S".to_owned());
    monkey.enabled = false;
    monkey.arrives = Some("R6.3".to_owned());
    mesh.submenu = vec![cube, sphere, monkey];
    mesh.accelerator = Some(0);
    grease.enabled = false;
    grease.arrives = Some("R7.1".to_owned());
    grease.starts_group = true;
    empty.accelerator = Some(0);
    empty.checked = Some(true);
    heading.heading = true;

    MenuListSpec { rows: vec![heading, mesh, grease, empty], ..MenuListSpec::default() }
}

fn open_add(stack: &mut PopupStack, spec: MenuListSpec) -> Result<PopupId, Box<dyn std::error::Error>> {
    let mut atlas = load_system_atlas()?;
    let (id, _) = open_in(
        stack,
        &mut atlas,
        spec_of(PopupContent::MenuList(spec), at(300.0, 200.0), PopupPlacement::FirstRowOnAnchor),
    )?;

    Ok(id)
}

fn highlighted_in(stack: &PopupStack, index: usize) -> Option<String> {
    match &stack.popups().get(index)?.region {
        PopupRegion::MenuList(list) => list.highlighted_key().map(str::to_owned),
        _ => None,
    }
}

fn chosen(reply: &StackReply) -> Option<(PopupId, &str, &PickedValue)> {
    reply.choices.first().map(|choice| (choice.popup, choice.control_id.as_str(), &choice.picked))
}

#[test]
fn hovering_a_submenu_row_opens_its_rows_beside_it_and_a_pick_reaches_the_root() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let root = open_add(&mut stack, add_menu())?;

    let mesh = target_centre(&mut stack, &mut atlas, "menu.mesh")?;
    let hover = stack.respond(&moved(mesh.x, mesh.y), 0.5, &mut atlas);

    assert!(hover.opened.is_empty(), "the reference waits 5 * U.menuthreshold2 (interface_handlers.cc:9418)");

    let hover = stack.respond(&ticked(), 0.5 + SUBMENU_OPEN_SECONDS, &mut atlas);
    let parent = stack.popups().first().ok_or("no parent")?.rect;
    let child = stack.popups().get(1).ok_or("no submenu")?.rect;

    assert_eq!(hover.opened.len(), 1);
    assert!((child.x - parent.max_x()).abs() < 1.0 + 8.0 && child.x >= parent.max_x() - 8.0);
    assert!((child.y + LIST_PADDING_POINTS + 0.5 * ROW_HEIGHT_POINTS - mesh.y).abs() < 0.5);

    let again = stack.respond(&moved(mesh.x + 4.0, mesh.y), 0.75, &mut atlas);

    assert!(again.opened.is_empty() && again.closed.is_empty());

    let sphere = target_centre(&mut stack, &mut atlas, OperatorId::MESH_PRIMITIVE_UV_SPHERE_ADD.idname())?;

    stack.respond(&moved(sphere.x, sphere.y), 0.6, &mut atlas);

    let parent_lit = highlighted_in(&stack, 0);
    let press = stack.respond(&pressed(sphere.x, sphere.y), 0.7, &mut atlas);

    assert_eq!(parent_lit.as_deref(), Some("menu.mesh"));
    assert_eq!(chosen(&press), Some((root, OperatorId::MESH_PRIMITIVE_UV_SPHERE_ADD.idname(), &PickedValue::Pressed)));
    assert!(stack.is_empty());

    Ok(())
}

#[test]
fn moving_back_onto_a_plain_row_closes_the_submenu() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_add(&mut stack, add_menu())?;

    let mesh = target_centre(&mut stack, &mut atlas, "menu.mesh")?;

    stack.respond(&moved(mesh.x, mesh.y), 0.5, &mut atlas);
    stack.respond(&ticked(), 0.5 + SUBMENU_OPEN_SECONDS, &mut atlas);

    let empty = target_centre(&mut stack, &mut atlas, OperatorId::OBJECT_EMPTY_ADD.idname())?;
    let back = stack.respond(&moved(empty.x, empty.y), 0.8, &mut atlas);

    assert_eq!(back.closed.len(), 1);
    assert_eq!(stack.popups().len(), 1);
    assert_eq!(highlighted_in(&stack, 0).as_deref(), Some(OperatorId::OBJECT_EMPTY_ADD.idname()));

    Ok(())
}

#[test]
fn arrows_skip_the_heading_right_opens_left_returns_and_escape_closes_every_level() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_add(&mut stack, add_menu())?;

    stack.respond(&key("down"), 0.5, &mut atlas);

    let first = highlighted_in(&stack, 0);

    stack.respond(&key("right"), 0.5, &mut atlas);

    let in_child = highlighted_in(&stack, 1);

    stack.respond(&key("left"), 0.5, &mut atlas);

    let after_left = stack.popups().len();

    stack.respond(&key("right"), 0.5, &mut atlas);

    let escape = stack.respond(&key("escape"), 0.5, &mut atlas);

    assert_eq!(first.as_deref(), Some("menu.mesh"));
    assert_eq!(in_child.as_deref(), Some(OperatorId::MESH_PRIMITIVE_CUBE_ADD.idname()));
    assert_eq!(after_left, 1);
    assert!(escape.closed.len() == 2 && escape.choices.is_empty() && stack.is_empty());

    Ok(())
}

#[test]
fn a_disabled_row_shows_its_arrival_and_cannot_be_picked() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_add(&mut stack, add_menu())?;

    let mesh = target_centre(&mut stack, &mut atlas, "menu.mesh")?;

    stack.respond(&moved(mesh.x, mesh.y), 0.5, &mut atlas);
    stack.respond(&ticked(), 0.5 + SUBMENU_OPEN_SECONDS, &mut atlas);

    let targets = stack.targets(&mut atlas);
    let monkey = targets
        .iter()
        .find(|(_, target)| target.control_id == OperatorId::MESH_PRIMITIVE_MONKEY_ADD.idname())
        .ok_or("no row")?;
    let texts: Vec<String> = stack
        .composed(&mut atlas)
        .ok_or("nothing drawn")?
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect();

    assert!(!monkey.1.enabled);
    assert!(texts.iter().any(|text| text == "Monkey \u{2014} R6.3"));
    assert!(texts.iter().any(|text| text == "Grease Pencil \u{2014} R7.1"));
    assert!(texts.iter().any(|text| text == "\u{21e7}S"));

    let centre = target_centre(&mut stack, &mut atlas, OperatorId::MESH_PRIMITIVE_MONKEY_ADD.idname())?;
    let press = stack.respond(&pressed(centre.x, centre.y), 0.6, &mut atlas);

    assert!(press.choices.is_empty());

    Ok(())
}

#[test]
fn accelerators_choose_and_typing_starts_the_menu_search() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let root = open_add(&mut stack, add_menu())?;

    let accelerated = stack.respond(&key("e"), 0.5, &mut atlas);

    assert_eq!(chosen(&accelerated), Some((root, OperatorId::OBJECT_EMPTY_ADD.idname(), &PickedValue::Pressed)));

    let mut by_letters = add_menu();

    by_letters.search_start = Some(MenuSearchStart::Letters);
    by_letters.searched_menu = Some(SEARCHED_MENU.to_owned());
    for shown in &mut by_letters.rows {
        shown.accelerator = None;
    }

    let lettered = open_add(&mut stack, by_letters)?;
    let commanded =
        stack.respond(&key_with("q", KeyModifiers { command: true, ..KeyModifiers::default() }), 0.5, &mut atlas);
    let typed = stack.respond(&key("q"), 0.5, &mut atlas);

    assert!(commanded.choices.is_empty());
    assert_eq!(
        chosen(&typed),
        Some((lettered, searched_menu_control(SEARCHED_MENU).as_str(), &PickedValue::Text("q".to_owned())))
    );

    let mut by_space = add_menu();

    by_space.search_start = Some(MenuSearchStart::Space);
    by_space.searched_menu = Some(SEARCHED_MENU.to_owned());

    let spaced = open_add(&mut stack, by_space)?;
    let space = stack.respond(&key("space"), 0.5, &mut atlas);

    assert_eq!(
        chosen(&space),
        Some((spaced, searched_menu_control(SEARCHED_MENU).as_str(), &PickedValue::Text(String::new())))
    );

    Ok(())
}

#[test]
fn a_submenu_without_room_on_the_right_opens_on_the_left() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let spec = spec_of(
        PopupContent::MenuList(add_menu()),
        at(SCREEN_WIDTH_POINTS - 60.0, 200.0),
        PopupPlacement::FirstRowOnAnchor,
    );

    open_in(&mut stack, &mut atlas, spec)?;

    let mesh = target_centre(&mut stack, &mut atlas, "menu.mesh")?;

    stack.respond(&moved(mesh.x, mesh.y), 0.5, &mut atlas);
    stack.respond(&ticked(), 0.5 + SUBMENU_OPEN_SECONDS, &mut atlas);

    let parent = stack.popups().first().ok_or("no parent")?.rect;
    let child = stack.popups().get(1).ok_or("no submenu")?.rect;

    assert!(child.max_x() <= parent.x + 8.0 + 0.5);

    Ok(())
}
