use melyth_interface::popup::menu_list_region::MenuListRegion;
use melyth_interface::popup::menu_list_spec::{MenuListSpec, MenuRow};
use melyth_interface::popup::menu_onset::{LONG_MENU_ROWS, MOST_EARLY_ROWS, ONSET_SECONDS};
use melyth_interface::popup::popup_geometry::PopupPlacement;
use melyth_interface::popup::popup_region::PopupRegion;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface_draw::point_rect::PointRect;

use crate::support::{TestOutcome, at, load_system_atlas, open_in, pressed, spec_of, ticked};

fn menu_of(rows: usize) -> MenuListSpec {
    let row = |index: usize| MenuRow {
        key: format!("object.row_{index}"),
        label: format!("Row {index}"),
        ..MenuRow::default()
    };

    MenuListSpec { rows: (0..rows).map(row).collect(), ..MenuListSpec::default() }
}

fn list_of(stack: &PopupStack) -> Result<&MenuListRegion, Box<dyn std::error::Error>> {
    match stack.popups().first().map(|popup| &popup.region) {
        Some(PopupRegion::MenuList(list)) => Ok(list),
        _ => Err("no menu is open".into()),
    }
}

fn opened(stack: &mut PopupStack, rows: usize) -> TestOutcome {
    let mut atlas = load_system_atlas()?;

    open_in(
        stack,
        &mut atlas,
        spec_of(PopupContent::MenuList(menu_of(rows)), at(400.0, 100.0), PopupPlacement::BelowAnchor),
    )?;

    Ok(())
}

fn choose(stack: &mut PopupStack, rows: usize, index: usize) -> TestOutcome {
    opened(stack, rows)?;

    let mut atlas = load_system_atlas()?;
    let popup = stack.popups().first().ok_or("no popup")?;
    let place = list_of(stack)?.row_rect(index).ok_or("the row is hidden")?.centre();
    let press = pressed(popup.rect.x + place.x, popup.rect.y + place.y);
    let reply = stack.respond(&press, 0.0, &mut atlas);

    assert_eq!(reply.choices.len(), 1);
    assert!(stack.is_empty());

    Ok(())
}

fn shares(stack: &PopupStack, rows: usize) -> Result<Vec<f32>, Box<dyn std::error::Error>> {
    let list = list_of(stack)?;

    Ok((0..rows).map(|index| list.row_share(index)).collect())
}

fn places(stack: &PopupStack, rows: usize) -> Result<Vec<Option<PointRect>>, Box<dyn std::error::Error>> {
    let list = list_of(stack)?;

    Ok((0..rows).map(|index| list.row_rect(index)).collect())
}

#[test]
fn a_chosen_row_shows_at_once_and_the_rest_fade_in_without_moving() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    stack.note_fading_menus(true);
    choose(&mut stack, LONG_MENU_ROWS, 5)?;
    opened(&mut stack, LONG_MENU_ROWS)?;

    let before = places(&stack, LONG_MENU_ROWS)?;
    let at_first = shares(&stack, LONG_MENU_ROWS)?;

    assert_eq!(at_first[5], 1.0);
    assert!(at_first.iter().enumerate().all(|(index, share)| index == 5 || *share == 0.0), "{at_first:?}");
    assert!(stack.respond(&ticked(), 10.0, &mut atlas).animating);
    assert!(stack.respond(&ticked(), 10.0 + ONSET_SECONDS * 0.5, &mut atlas).redraw);
    assert!((shares(&stack, LONG_MENU_ROWS)?[0] - 0.5).abs() < 1e-3);
    assert_eq!(places(&stack, LONG_MENU_ROWS)?, before);

    let settled = stack.respond(&ticked(), 10.0 + ONSET_SECONDS, &mut atlas);

    assert!(settled.redraw && !settled.animating);
    assert!(shares(&stack, LONG_MENU_ROWS)?.iter().all(|share| *share == 1.0));
    assert_eq!(places(&stack, LONG_MENU_ROWS)?, before);
    const { assert!(ONSET_SECONDS < 0.25) };

    Ok(())
}

#[test]
fn a_row_can_be_chosen_while_it_is_still_fading_in() -> TestOutcome {
    let mut stack = PopupStack::new();

    stack.note_fading_menus(true);
    choose(&mut stack, LONG_MENU_ROWS, 5)?;

    choose(&mut stack, LONG_MENU_ROWS, 0)
}

#[test]
fn a_menu_opens_whole_when_it_is_short_unknown_or_fading_is_off() -> TestOutcome {
    let whole =
        |stack: &PopupStack, rows: usize| shares(stack, rows).map(|found| found.iter().all(|share| *share == 1.0));
    let mut stack = PopupStack::new();

    choose(&mut stack, LONG_MENU_ROWS, 5)?;
    opened(&mut stack, LONG_MENU_ROWS)?;
    assert!(whole(&stack, LONG_MENU_ROWS)?, "fading is off");

    stack.note_fading_menus(true);
    opened(&mut stack, LONG_MENU_ROWS - 1)?;
    assert!(whole(&stack, LONG_MENU_ROWS - 1)?, "the menu is short");

    let mut fresh = PopupStack::new();

    fresh.note_fading_menus(true);
    opened(&mut fresh, LONG_MENU_ROWS)?;
    assert!(whole(&fresh, LONG_MENU_ROWS)?, "nothing was chosen before");

    Ok(())
}

#[test]
fn only_the_rows_chosen_most_show_at_once() -> TestOutcome {
    let mut stack = PopupStack::new();

    stack.note_fading_menus(true);

    for index in [1, 2, 2, 3, 3, 4, 4] {
        choose(&mut stack, LONG_MENU_ROWS, index)?;
    }

    opened(&mut stack, LONG_MENU_ROWS)?;

    let early: Vec<usize> = shares(&stack, LONG_MENU_ROWS)?
        .iter()
        .enumerate()
        .filter(|(_, share)| **share == 1.0)
        .map(|(index, _)| index)
        .collect();

    assert_eq!(early, [2, 3, 4]);
    assert_eq!(early.len(), MOST_EARLY_ROWS);

    Ok(())
}
