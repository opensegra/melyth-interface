use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton};
use melyth_interface::popup::menu_accelerator_keys::assigned_accelerators;
use melyth_interface::popup::menu_list_region::{
    KEEP_OPEN_SECONDS, KEYNAV_LOCK_POINTS, POPUP_BOUNDS_POINTS, PULLDOWN_BOUNDS_POINTS,
};
use melyth_interface::popup::menu_list_spec::{MenuListSpec, MenuRow, ROW_HEIGHT_POINTS};
use melyth_interface::popup::popup_geometry::{PopupPlacement, SpecRect};
use melyth_interface::popup::popup_region::PopupRegion;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;

use crate::support::{
    TestOutcome, at, key, key_with, load_system_atlas, moved, open_in, pressed_with, released_with, scrolled, spec_of,
    target_centre, ticked,
};

fn row(key: &str, label: &str) -> MenuRow {
    MenuRow { key: key.to_owned(), label: label.to_owned(), ..MenuRow::default() }
}

fn three_rows() -> MenuListSpec {
    MenuListSpec {
        rows: vec![row("one", "Select Box"), row("two", "Move"), row("three", "Rotate")],
        ..MenuListSpec::default()
    }
}

fn many_rows(count: usize) -> MenuListSpec {
    MenuListSpec {
        rows: (0..count).map(|index| row(&format!("row{index}"), &format!("Row {index}"))).collect(),
        ..MenuListSpec::default()
    }
}

fn open_menu(
    stack: &mut PopupStack,
    spec: MenuListSpec,
    placement: PopupPlacement,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut atlas = load_system_atlas()?;

    open_in(stack, &mut atlas, spec_of(PopupContent::MenuList(spec), at(300.0, 200.0), placement))?;

    Ok(())
}

fn highlighted(stack: &PopupStack) -> Option<String> {
    match &stack.popups().first()?.region {
        PopupRegion::MenuList(list) => list.highlighted_key().map(str::to_owned),
        _ => None,
    }
}

fn menu_width(stack: &PopupStack) -> Option<f32> {
    match &stack.popups().first()?.region {
        PopupRegion::MenuList(list) => Some(list.size_points().0),
        _ => None,
    }
}

fn shown_rows(stack: &PopupStack) -> usize {
    let Some(PopupRegion::MenuList(list)) = stack.popups().first().map(|popup| &popup.region) else { return 0 };

    (0..64).filter(|index| list.row_rect(*index).is_some()).count()
}

#[test]
fn an_arrow_step_past_the_end_wraps_to_the_opposite_end() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_menu(&mut stack, three_rows(), PopupPlacement::FirstRowOnAnchor)?;

    for _ in 0..4 {
        stack.respond(&key("down"), 0.0, &mut atlas);
    }

    let wrapped_down = highlighted(&stack);

    stack.respond(&key("up"), 0.0, &mut atlas);

    let wrapped_up = highlighted(&stack);

    assert_eq!(
        wrapped_down.as_deref(),
        Some("one"),
        "nothing active takes button_first, and a step past the last row wraps to it (handlers.cc:11812-11840)"
    );
    assert_eq!(wrapped_up.as_deref(), Some("three"), "and up from the first row wraps to the last");

    Ok(())
}

#[test]
fn an_arrow_step_that_changes_nothing_leaves_a_submenu_alone() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let only = MenuListSpec { rows: vec![row("one", "Only")], ..MenuListSpec::default() };

    open_menu(&mut stack, only, PopupPlacement::FirstRowOnAnchor)?;
    stack.respond(&key("down"), 0.0, &mut atlas);

    let again = stack.respond(&key("down"), 0.0, &mut atlas);

    assert!(
        again.closed.is_empty(),
        "the reference closes a sub-level by exiting the row that owned it, so an unchanged highlight closes nothing"
    );

    Ok(())
}

#[test]
fn an_accelerator_on_a_disabled_row_is_skipped_and_the_menu_stays_open() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let mut disabled = row("two", "Move");

    disabled.enabled = false;

    let spec = MenuListSpec { rows: vec![row("one", "Select Box"), disabled], ..MenuListSpec::default() };

    open_menu(&mut stack, spec, PopupPlacement::FirstRowOnAnchor)?;

    let pressed = stack.respond(&key("m"), 0.0, &mut atlas);

    assert!(
        pressed.choices.is_empty() && !stack.is_empty(),
        "the reference skips a BUT_DISABLED row when matching menu_key (interface_handlers.cc:12043)"
    );

    Ok(())
}

#[test]
fn accelerators_are_assigned_two_passes_per_block_and_never_share_a_letter() {
    let mut toggle = row("four", "Mirror");

    toggle.checked = Some(false);

    let rows = vec![row("one", "Move"), row("two", "Mesh"), row("three", "Add Modifier"), toggle];
    let assigned = assigned_accelerators(&rows);
    let letters: Vec<Option<char>> = assigned
        .iter()
        .zip(&rows)
        .map(|(offset, row)| {
            offset.and_then(|offset| row.label.chars().nth(usize::try_from(offset).unwrap_or_default()))
        })
        .collect();

    assert_eq!(
        letters,
        vec![Some('M'), Some('e'), Some('A'), Some('i')],
        "menu_block_set_keyaccels takes word initials first, then any free letter (interface.cc:1322)"
    );
}

#[test]
fn a_set_accelerator_is_kept_and_takes_its_letter() {
    let mut set = row("two", "Mesh");

    set.accelerator = Some(1);

    let rows = vec![row("one", "Move"), set];
    let assigned = assigned_accelerators(&rows);

    assert_eq!(assigned, vec![Some(0), Some(1)], "the reference leaves a button whose menu_key is already set");
}

#[test]
fn the_left_arrow_closes_a_root_pulldown_too() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_menu(&mut stack, three_rows(), PopupPlacement::BelowAnchor)?;

    let left = stack.respond(&key("left"), 0.0, &mut atlas);

    assert!(
        !left.closed.is_empty() && stack.is_empty(),
        "EVT_LEFTARROWKEY returns RETURN_OUT for every BLOCK_LOOP block (interface_handlers.cc:11686)"
    );

    Ok(())
}

#[test]
fn a_menu_taller_than_the_screen_clips_and_scrolls_instead_of_spilling_into_columns() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_menu(&mut stack, many_rows(60), PopupPlacement::BelowAnchor)?;

    let first_shown = shown_rows(&stack);
    let Some(PopupRegion::MenuList(list)) = stack.popups().first().map(|popup| &popup.region) else {
        return Err("not a menu list".into());
    };

    let top_row = list.row_rect(0);
    let last_row = list.row_rect(59);

    assert!(top_row.is_some() && last_row.is_none(), "a clipped menu shows its first rows only");
    assert!(first_shown < 60, "{first_shown} rows of sixty fit the screen");

    stack.respond(&moved(310.0, 400.0), 0.0, &mut atlas);

    let rolled = stack.respond(&scrolled(310.0, 400.0, -ROW_HEIGHT_POINTS), 0.0, &mut atlas);
    let Some(PopupRegion::MenuList(after)) = stack.popups().first().map(|popup| &popup.region) else {
        return Err("not a menu list".into());
    };

    assert!(rolled.redraw && after.row_rect(0).is_none(), "the wheel scrolls a clipped menu (handlers.cc:11749)");

    Ok(())
}

#[test]
fn a_secondary_press_inside_the_menu_keeps_it_open() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_menu(&mut stack, three_rows(), PopupPlacement::FirstRowOnAnchor)?;

    let centre = target_centre(&mut stack, &mut atlas, "two")?;
    let secondary = stack.respond(&pressed_with(centre.x, centre.y, LogicalPointerButton::Secondary), 0.0, &mut atlas);

    assert!(
        secondary.closed.is_empty() && stack.popups().len() == 1,
        "the reference only closes on a right press outside the block (interface_handlers.cc:11670)"
    );

    Ok(())
}

#[test]
fn a_number_key_picks_the_nth_row_and_alt_adds_ten() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let heading = MenuRow { heading: true, ..row("head", "Tools") };
    let spec = MenuListSpec {
        rows: vec![heading, row("one", "Select Box"), row("two", "Move"), row("three", "Rotate")],
        ..MenuListSpec::default()
    };

    open_menu(&mut stack, spec.clone(), PopupPlacement::FirstRowOnAnchor)?;

    let second = stack.respond(&key("2"), 0.0, &mut atlas);

    open_menu(&mut stack, spec, PopupPlacement::FirstRowOnAnchor)?;

    let alt = stack.respond(&key_with("2", KeyModifiers { option: true, ..KeyModifiers::default() }), 0.0, &mut atlas);

    assert_eq!(
        second.choices.first().map(|choice| choice.control_id.as_str()),
        Some("two"),
        "a BLOCK_NUMSELECT block counts the rows that are not labels (interface_handlers.cc:11925)"
    );
    assert!(alt.choices.is_empty(), "Alt asks for the twelfth row, which this menu has not got");

    Ok(())
}

#[test]
fn a_small_pointer_move_after_an_arrow_key_is_swallowed() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_menu(&mut stack, three_rows(), PopupPlacement::FirstRowOnAnchor)?;

    let third = target_centre(&mut stack, &mut atlas, "three")?;

    stack.respond(&moved(third.x, third.y), 0.0, &mut atlas);
    stack.respond(&key("up"), 0.0, &mut atlas);

    let locked = highlighted(&stack);

    stack.respond(&moved(third.x + KEYNAV_LOCK_POINTS - 1.0, third.y), 0.0, &mut atlas);

    let still = highlighted(&stack);

    stack.respond(&moved(third.x + KEYNAV_LOCK_POINTS + 4.0, third.y), 0.0, &mut atlas);

    let freed = highlighted(&stack);

    assert_eq!(locked.as_deref(), Some("two"), "the arrow key moved the highlight off the hovered row");
    assert_eq!(still.as_deref(), Some("two"), "BUTTON_KEYNAV_PX_LIMIT swallows motion under 8 px (handlers.cc:11157)");
    assert_eq!(freed.as_deref(), Some("three"), "and a longer move hands the menu back to the pointer");

    Ok(())
}

#[test]
fn a_middle_mouse_pan_keeps_the_menu_open_for_four_tenths_of_a_second() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let mut spec = spec_of(
        PopupContent::MenuList(many_rows(60)),
        SpecRect { x: 300.0, y: 200.0, width: 120.0, height: 20.0 },
        PopupPlacement::BelowAnchor,
    );

    spec.closes_on_leave = true;
    open_in(&mut stack, &mut atlas, spec)?;

    let rect = stack.popups().first().ok_or("no popup")?.rect;
    let inside = (rect.x + 10.0, rect.y + 60.0);

    stack.respond(&pressed_with(inside.0, inside.1, LogicalPointerButton::Middle), 0.0, &mut atlas);

    let panned = stack.respond(&moved(inside.0, inside.1 - 3.0 * ROW_HEIGHT_POINTS), 0.0, &mut atlas);

    assert!(panned.redraw, "middle-mouse panning scrolls the menu (interface_handlers.cc:11489)");

    let far = (rect.max_x() + 200.0, rect.max_y() + 200.0);

    stack.respond(&released_with(far.0, far.1, LogicalPointerButton::Middle), 0.0, &mut atlas);
    stack.respond(&moved(far.0, far.1), 0.1, &mut atlas);

    assert_eq!(stack.popups().len(), 1, "the keep-open timer holds the menu after a pan ends outside it");

    stack.respond(&ticked(), KEEP_OPEN_SECONDS + 0.1, &mut atlas);
    stack.respond(&moved(far.0 + 200.0, far.1 + 200.0), KEEP_OPEN_SECONDS + 0.2, &mut atlas);

    assert!(stack.is_empty(), "and lets it close once menu_keep_open_duration has passed");

    Ok(())
}

#[test]
fn return_with_nothing_highlighted_closes_the_menu() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_menu(&mut stack, three_rows(), PopupPlacement::FirstRowOnAnchor)?;

    let returned = stack.respond(&key("return"), 0.0, &mut atlas);

    assert!(
        returned.choices.is_empty() && stack.is_empty(),
        "with nothing active the reference returns RETURN_CANCEL | RETURN_POPUP_OK (handlers.cc:11899)"
    );

    Ok(())
}

#[test]
fn a_header_pulldown_is_three_units_wider_than_its_widest_label() -> TestOutcome {
    let mut pulldown = PopupStack::new();
    let mut at_pointer = PopupStack::new();
    let long_enough_to_clear_the_minimum = || MenuListSpec {
        rows: vec![row("one", "Set Origin to Centre of Mass (Volume)"), row("two", "Convert to Grease Pencil")],
        ..MenuListSpec::default()
    };

    open_menu(&mut pulldown, long_enough_to_clear_the_minimum(), PopupPlacement::BelowAnchor)?;
    open_menu(&mut at_pointer, long_enough_to_clear_the_minimum(), PopupPlacement::FirstRowOnAnchor)?;

    let wide = menu_width(&pulldown).ok_or("no pulldown")?;
    let narrow = menu_width(&at_pointer).ok_or("no popup")?;

    assert!(
        (wide - narrow - (PULLDOWN_BOUNDS_POINTS - POPUP_BOUNDS_POINTS)).abs() < 1.5,
        "a pulldown takes 3 * UI_UNIT_X and a menu at the pointer 2.5, above UI_MENU_WIDTH_MIN's floor of \
         180 (interface.cc:581-586, interface_region_menu_popup.cc:376, interface_intern.hh:69), got \
         {wide} vs {narrow}"
    );

    Ok(())
}

#[test]
fn a_submenu_stays_open_while_the_pointer_crosses_its_parents_safety_rects() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let mut parent = row("menu.mesh", "Mesh");

    parent.submenu = vec![
        row(OperatorId::MESH_PRIMITIVE_CUBE_ADD.idname(), "Cube"),
        row(OperatorId::MESH_PRIMITIVE_UV_SPHERE_ADD.idname(), "UV Sphere"),
    ];

    let mut spec = spec_of(
        PopupContent::MenuList(MenuListSpec { rows: vec![parent], ..MenuListSpec::default() }),
        SpecRect { x: 300.0, y: 200.0, width: 120.0, height: 20.0 },
        PopupPlacement::BelowAnchor,
    );

    spec.closes_on_leave = true;
    open_in(&mut stack, &mut atlas, spec)?;

    let mesh = target_centre(&mut stack, &mut atlas, "menu.mesh")?;

    stack.respond(&moved(mesh.x, mesh.y), 0.0, &mut atlas);
    stack.respond(&ticked(), 1.0, &mut atlas);

    assert_eq!(stack.popups().len(), 2, "the submenu opened");

    let parent = stack.popups().first().ok_or("no parent")?.rect;

    stack.respond(&moved(parent.x + 5.0, parent.max_y() + 5.0), 2.5, &mut atlas);
    stack.respond(&moved(parent.x + 5.0, parent.max_y() + 30.0), 4.0, &mut atlas);

    assert_eq!(
        stack.popups().len(),
        2,
        "a point in the parent chain's safety rect keeps every level (interface_region_popup.cc:331)"
    );

    Ok(())
}
