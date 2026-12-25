use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::hit_path::region_event::KeyModifiers;
use melyth_interface::popup::menu_list_region::{LIST_PADDING_POINTS, WHEEL_ROW_STEP_POINTS};
use melyth_interface::popup::menu_list_spec::{KeyChord, MenuListSpec, MenuRow, ROW_HEIGHT_POINTS};
use melyth_interface::popup::menu_row_places::SEPARATOR_HEIGHT_POINTS;
use melyth_interface::popup::popup_event::PopupEvent;
use melyth_interface::popup::popup_geometry::PopupPlacement;
use melyth_interface::popup::popup_region::PopupRegion;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;

use crate::support::{
    TestOutcome, at, key, key_with, load_system_atlas, moved, open_in, pressed, scrolled, spec_of, target_centre,
};
use melyth_interface::popup::popup_geometry::SpecRect;

fn row(key: &str, label: &str, starts_group: bool) -> MenuRow {
    MenuRow {
        key: key.to_owned(),
        label: label.to_owned(),
        icon: Some("cursorarrow".to_owned()),
        shortcut: None,
        chord: None,
        enabled: true,
        checked: None,
        starts_group,
        arrives: None,
        tooltip: None,
        ..MenuRow::default()
    }
}

fn toolbar_list() -> MenuListSpec {
    let mut move_row = row("tool.move", "Move", false);

    move_row.shortcut = Some("G".to_owned());
    move_row.chord = Some(KeyChord { key: "g".to_owned(), ..KeyChord::default() });
    move_row.tooltip = Some("Move the selection".to_owned());

    let mut disabled = row("tool.annotate", "Annotate", true);

    disabled.enabled = false;
    disabled.arrives = Some("R4.2".to_owned());

    MenuListSpec {
        rows: vec![row("tool.select", "Select Box", false), move_row, disabled, row("tool.measure", "Measure", false)],
        width_points: Some(260.0),
        opening_key: Some("space".to_owned()),
        tap_seconds: 0.2,
        precise_wheel: true,
        ..MenuListSpec::default()
    }
}

fn open_toolbar(stack: &mut PopupStack) -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let spec = spec_of(PopupContent::MenuList(toolbar_list()), at(400.0, 300.0), PopupPlacement::FirstRowOnAnchor);

    open_in(stack, &mut atlas, spec)?;

    Ok(())
}

fn highlighted(stack: &PopupStack) -> Option<String> {
    match &stack.popups().first()?.region {
        PopupRegion::MenuList(list) => list.highlighted_key().map(str::to_owned),
        _ => None,
    }
}

#[test]
fn toolbar_list_opens_with_its_first_row_under_the_pointer_and_groups_spaced() -> TestOutcome {
    let mut stack = PopupStack::new();

    open_toolbar(&mut stack)?;

    let popup = stack.popups().first().ok_or("no popup")?;
    let expected_height = 2.0 * LIST_PADDING_POINTS + 4.0 * ROW_HEIGHT_POINTS + SEPARATOR_HEIGHT_POINTS;

    assert!((popup.rect.x - (400.0 - LIST_PADDING_POINTS)).abs() < 0.01);
    assert!((popup.rect.y + LIST_PADDING_POINTS + ROW_HEIGHT_POINTS * 0.5 - 300.0).abs() < 0.01);
    assert!((popup.rect.height - expected_height).abs() < 0.01 && (popup.rect.width - 260.0).abs() < 0.01);

    Ok(())
}

#[test]
fn hovering_highlights_and_clicking_picks_the_row() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_toolbar(&mut stack)?;

    let centre = target_centre(&mut stack, &mut atlas, "tool.move")?;
    let hover = stack.respond(&moved(centre.x, centre.y), 0.5, &mut atlas);
    let shown = highlighted(&stack);
    let press = stack.respond(&pressed(centre.x, centre.y), 0.5, &mut atlas);

    assert!(hover.redraw && hover.consumed);
    assert_eq!(shown.as_deref(), Some("tool.move"));
    assert_eq!(press.choices.first().map(|choice| choice.control_id.as_str()), Some("tool.move"));
    assert!(stack.is_empty());

    Ok(())
}

#[test]
fn a_disabled_row_keeps_the_menu_open_without_a_pick_and_outside_presses_close() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_toolbar(&mut stack)?;

    let disabled = target_centre(&mut stack, &mut atlas, "tool.annotate")?;
    let disabled_press = stack.respond(&pressed(disabled.x, disabled.y), 0.5, &mut atlas);

    assert!(
        disabled_press.choices.is_empty() && disabled_press.closed.is_empty() && stack.popups().len() == 1,
        "the reference skips a BUT_DISABLED row and leaves the menu up (interface_handlers.cc:12043)"
    );

    let outside = stack.respond(&pressed(1200.0, 800.0), 0.5, &mut atlas);

    assert!(outside.choices.is_empty() && outside.consumed && stack.is_empty());

    Ok(())
}

#[test]
fn wheel_arrows_return_and_shortcut_keys_choose() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_toolbar(&mut stack)?;

    stack.respond(&scrolled(400.0, 300.0, -ROW_HEIGHT_POINTS), 0.5, &mut atlas);

    let after_wheel = highlighted(&stack);

    stack.respond(&key("down"), 0.5, &mut atlas);

    let after_down = highlighted(&stack);

    stack.respond(&key("up"), 0.5, &mut atlas);

    let returned = stack.respond(&key("return"), 0.5, &mut atlas);

    open_toolbar(&mut stack)?;

    let shifted =
        stack.respond(&key_with("g", KeyModifiers { shift: true, ..KeyModifiers::default() }), 0.5, &mut atlas);
    let chord = stack.respond(&key("g"), 0.5, &mut atlas);

    assert_eq!(after_wheel.as_deref(), Some("tool.select"));
    assert_eq!(after_down.as_deref(), Some("tool.move"));
    assert_eq!(returned.choices.first().map(|choice| choice.control_id.as_str()), Some("tool.select"));
    assert!(shifted.choices.is_empty());
    assert_eq!(chord.choices.first().map(|choice| choice.control_id.as_str()), Some("tool.move"));

    Ok(())
}

#[test]
fn releasing_the_opening_key_after_a_hold_picks_the_highlighted_row() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_toolbar(&mut stack)?;

    let centre = target_centre(&mut stack, &mut atlas, "tool.measure")?;

    stack.respond(&moved(centre.x, centre.y), 0.1, &mut atlas);

    let tap = stack.respond(&PopupEvent::KeyReleased { key: "space".to_owned() }, 0.1, &mut atlas);
    let hold = stack.respond(&PopupEvent::KeyReleased { key: "space".to_owned() }, 0.4, &mut atlas);

    assert!(tap.choices.is_empty());
    assert_eq!(hold.choices.first().map(|choice| choice.control_id.as_str()), Some("tool.measure"));

    Ok(())
}

#[test]
fn hovering_a_row_shows_its_tooltip() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_toolbar(&mut stack)?;

    let moving = target_centre(&mut stack, &mut atlas, "tool.move")?;
    let on_move = stack.respond(&moved(moving.x, moving.y), 0.5, &mut atlas);
    let selecting = target_centre(&mut stack, &mut atlas, "tool.select")?;
    let on_select = stack.respond(&moved(selecting.x, selecting.y), 0.6, &mut atlas);

    assert_eq!(on_move.tooltip.as_deref(), Some("Move the selection"));
    assert_eq!(on_select.tooltip, None);

    Ok(())
}

fn unit_system_menu() -> MenuListSpec {
    MenuListSpec {
        rows: vec![row("NONE", "None", false), row("METRIC", "Metric", false), row("IMPERIAL", "Imperial", false)],
        ..MenuListSpec::default()
    }
}

fn dropdown_button() -> SpecRect {
    SpecRect { x: 500.0, y: 300.0, width: 240.0, height: 20.0 }
}

#[test]
fn a_dropdown_menu_is_at_least_as_wide_as_its_button() -> TestOutcome {
    let mut stack = PopupStack::new();
    let mut atlas = load_system_atlas()?;
    let spec = spec_of(PopupContent::MenuList(unit_system_menu()), dropdown_button(), PopupPlacement::BelowAnchor);

    open_in(&mut stack, &mut atlas, spec)?;

    let PopupRegion::MenuList(menu) = &stack.popups().first().ok_or("no popup")?.region else {
        return Err("not a menu list".into());
    };

    let (drawn_width, _) = menu.size_points();

    assert!(drawn_width >= 240.0, "menu draws {drawn_width} points wide");

    Ok(())
}

#[test]
fn a_menu_that_closes_on_leave_closes_only_past_its_safety_margin() -> TestOutcome {
    let mut stack = PopupStack::new();
    let mut atlas = load_system_atlas()?;
    let mut spec = spec_of(PopupContent::MenuList(unit_system_menu()), dropdown_button(), PopupPlacement::BelowAnchor);

    spec.closes_on_leave = true;
    open_in(&mut stack, &mut atlas, spec)?;

    let rect = stack.popups().first().ok_or("no popup")?.rect;

    stack.respond(&moved(510.0, 310.0), 0.0, &mut atlas);
    stack.respond(&moved(rect.max_x() + 30.0, rect.y + 10.0), 0.0, &mut atlas);

    assert_eq!(stack.popups().len(), 1, "inside the anchor or the margin keeps the menu");

    stack.respond(&moved(rect.max_x() + 60.0, rect.y + 10.0), 0.0, &mut atlas);

    let left = stack.respond(&moved(rect.max_x() + 260.0, rect.y + 10.0), 0.0, &mut atlas);

    assert!(
        stack.popups().is_empty(),
        "once the pointer is past the margin and heading nowhere near the menu it closes (handlers.cc:11094-11141)"
    );
    assert_eq!(left.closed.len(), 1);

    Ok(())
}

#[test]
fn a_menu_that_stays_on_leave_ignores_a_far_pointer() -> TestOutcome {
    let mut stack = PopupStack::new();
    let mut atlas = load_system_atlas()?;
    let spec = spec_of(PopupContent::MenuList(unit_system_menu()), dropdown_button(), PopupPlacement::BelowAnchor);

    open_in(&mut stack, &mut atlas, spec)?;
    stack.respond(&moved(1300.0, 800.0), 0.0, &mut atlas);

    assert_eq!(stack.popups().len(), 1);

    Ok(())
}

#[test]
fn one_wheel_event_moves_the_highlight_one_row_however_far_it_scrolls() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let mut list = toolbar_list();

    list.precise_wheel = false;
    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::MenuList(list), at(400.0, 300.0), PopupPlacement::FirstRowOnAnchor),
    )?;

    stack.respond(&key("down"), 0.5, &mut atlas);

    let start = highlighted(&stack);

    stack.respond(&scrolled(400.0, 300.0, -3.0 * WHEEL_ROW_STEP_POINTS), 0.5, &mut atlas);

    let after_big_wheel = highlighted(&stack);

    stack.respond(&scrolled(400.0, 300.0, 5.0), 0.5, &mut atlas);

    let after_nudge = highlighted(&stack);

    stack.respond(&scrolled(400.0, 300.0, -WHEEL_ROW_STEP_POINTS), 0.5, &mut atlas);

    let past_disabled = highlighted(&stack);

    assert_eq!(start.as_deref(), Some("tool.select"));
    assert_eq!(after_big_wheel.as_deref(), Some("tool.move"), "three notches in one event step one row");
    assert_eq!(after_nudge.as_deref(), Some("tool.move"), "a nudge back resets the travel and moves nothing");
    assert_eq!(past_disabled.as_deref(), Some("tool.annotate"), "the wheel steps onto the next row as the arrows do");

    Ok(())
}

fn editor_type_menu(column_per_heading: bool) -> MenuListSpec {
    let heading = |key: &str, label: &str| MenuRow { heading: true, starts_group: true, ..row(key, label, false) };

    MenuListSpec {
        rows: vec![
            heading("general", "General"),
            row("viewport", "3D Viewport", false),
            row("image", "Image Editor", false),
            heading("animation", "Animation"),
            row("dopesheet", "Dope Sheet", false),
            row("timeline", "Timeline", false),
            row("graph", "Graph Editor", false),
            heading("data", "Data"),
            row("outliner", "Outliner", false),
        ],
        column_per_heading,
        ..MenuListSpec::default()
    }
}

#[test]
fn an_enum_menu_with_categories_puts_each_category_in_its_own_column() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::MenuList(editor_type_menu(false)), at(400.0, 300.0), PopupPlacement::BelowAnchor),
    )?;

    let PopupRegion::MenuList(single) = &stack.popups().first().ok_or("no popup")?.region else {
        return Err("not a menu list".into());
    };

    let (single_width, single_height) = single.size_points();

    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::MenuList(editor_type_menu(true)), at(400.0, 300.0), PopupPlacement::BelowAnchor),
    )?;

    let PopupRegion::MenuList(columned) = &stack.popups().first().ok_or("no popup")?.region else {
        return Err("not a menu list".into());
    };

    let (width, height) = columned.size_points();
    let general = columned.row_rect(0).ok_or("no General")?;
    let animation = columned.row_rect(3).ok_or("no Animation")?;
    let data_heading = columned.row_rect(7).ok_or("no Data")?;
    let graph = columned.row_rect(6).ok_or("no Graph Editor")?;

    assert!(
        (animation.y - general.y).abs() < 0.01 && (data_heading.y - general.y).abs() < 0.01,
        "each heading tops a column"
    );
    assert!(
        animation.x > general.max_x() - 0.01 && data_heading.x > animation.max_x() - 0.01,
        "columns sit side by side"
    );
    assert!((height - (graph.max_y() + LIST_PADDING_POINTS)).abs() < 0.01, "as tall as the tallest column");
    assert!(height < single_height, "{height} against {single_height}");
    assert!(
        (width - (3.0 * general.width + 2.0 * LIST_PADDING_POINTS)).abs() < 0.01,
        "block_bounds_calc_text lays each column out at the same pitch, so three of them are three \
         times one plus the menu's padding (interface.cc:452-466), got {width} against {single_width}"
    );

    Ok(())
}

#[test]
fn a_menu_keeps_its_icon_column_even_where_no_row_carries_an_icon() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let width_of = |atlas: &mut _, icon: Option<&str>| -> Result<f32, Box<dyn std::error::Error>> {
        let mut stack = PopupStack::new();
        let named = |key: &str, label: &str| MenuRow { icon: icon.map(str::to_owned), ..row(key, label, false) };
        let spec = MenuListSpec {
            rows: vec![named(OperatorId::MESH_SELECT_ALL.idname(), "All"), named("mesh.select_none", "None")],
            ..MenuListSpec::default()
        };

        open_in(
            &mut stack,
            atlas,
            spec_of(PopupContent::MenuList(spec), at(300.0, 300.0), PopupPlacement::BelowAnchor),
        )?;

        Ok(stack.popups().first().map(|popup| popup.rect.width).ok_or("no menu")?)
    };

    let bare = width_of(&mut atlas, None)?;
    let iconed = width_of(&mut atlas, Some("OUTLINER_OB_MESH"))?;

    assert!((bare - iconed).abs() < 0.5, "a menu is as wide with icons as without, because the column is always there");

    Ok(())
}

#[test]
fn a_row_with_an_icon_draws_it_in_that_column() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let mut mesh = row("menu.VIEW3D_MT_mesh_add", "Mesh", false);

    mesh.icon = Some("OUTLINER_OB_MESH".to_owned());

    let spec = MenuListSpec { rows: vec![mesh], ..MenuListSpec::default() };

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::MenuList(spec), at(300.0, 300.0), PopupPlacement::BelowAnchor),
    )?;

    let composed = stack.composed(&mut atlas).ok_or("nothing composed")?;
    let drawn = composed.items.iter().any(|draw_item| match draw_item {
        DrawItem::Icon(mark) => mark.icon == "OUTLINER_OB_MESH",
        _ => false,
    });

    assert!(drawn, "the row's own icon is drawn");

    Ok(())
}

#[test]
fn a_menu_asked_for_taller_rows_gives_every_row_that_height() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let tool_rows = || vec![row("scale", "Scale", false), row("scale_cage", "Scale Cage", false)];
    let mut rects_of = |scale: Option<f32>| -> Result<(PointRect, PointRect), String> {
        let spec = MenuListSpec { rows: tool_rows(), rows_scale_y: scale, ..MenuListSpec::default() };
        let mut stack = PopupStack::new();

        open_in(
            &mut stack,
            &mut atlas,
            spec_of(PopupContent::MenuList(spec), at(400.0, 300.0), PopupPlacement::BelowAnchor),
        )
        .map_err(|problem| problem.to_string())?;

        let PopupRegion::MenuList(list) = &stack.popups().first().ok_or("no popup")?.region else {
            return Err("not a menu list".to_owned());
        };

        Ok((list.row_rect(0).ok_or("no first row")?, list.row_rect(1).ok_or("no second row")?))
    };

    let (plain_first, plain_second) = rects_of(None)?;
    let (tall_first, tall_second) = rects_of(Some(2.0))?;

    assert_eq!(plain_first.height, ROW_HEIGHT_POINTS);
    assert_eq!(
        tall_first.height,
        2.0 * ROW_HEIGHT_POINTS,
        "the reference's tool flyout sets scale_y to two, so its rows are twice as tall"
    );
    assert_eq!(
        tall_second.y - tall_first.y,
        2.0 * (plain_second.y - plain_first.y),
        "and the row below sits a whole doubled row down"
    );

    Ok(())
}
