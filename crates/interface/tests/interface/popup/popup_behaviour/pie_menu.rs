use melyth_action_values::operator_connection::OperatorId;
use std::time::Instant;

use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::LogicalPointerButton;
use melyth_interface::popup::pie_menu_spec::{PieAccelerator, PieEntry, PieMenuSpec};
use melyth_interface::popup::popup_event::PopupEvent;
use melyth_interface::popup::popup_geometry::PopupPlacement;
use melyth_interface::popup::popup_region::PopupRegion;
use melyth_interface::popup::popup_reply::{PickedValue, PopupChoice};
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_screen_values::screen_geometry::pie_menu::PieDirection;

use crate::support::{TestOutcome, at, key, load_system_atlas, moved, open_in, pressed, pressed_with, spec_of};

const RADIUS_POINTS: f32 = 100.0;
const THRESHOLD_POINTS: f32 = 12.0;
const OPEN_BUDGET_MILLISECONDS: f64 = 0.5;

fn entry(direction: PieDirection, key: &str, title: &str) -> PieEntry {
    PieEntry {
        direction,
        key: key.to_owned(),
        title: title.to_owned(),
        icon: None,
        arrives: None,
        accelerator: None,
        on: false,
        enabled: true,
        operation: None,
    }
}

fn shading_pie() -> PieMenuSpec {
    let mut disabled = entry(PieDirection::South, OperatorId::VIEW3D_TOGGLE_XRAY.idname(), "Toggle X-Ray");

    disabled.enabled = false;

    let mut accelerated = entry(PieDirection::North, "shading.solid", "Solid");

    accelerated.accelerator = Some(PieAccelerator { key: "s".to_owned(), offset: 0 });

    PieMenuSpec {
        title: "Shading".to_owned(),
        items: vec![
            entry(PieDirection::West, "shading.wireframe", "Wireframe"),
            entry(PieDirection::East, "shading.rendered", "Rendered"),
            disabled,
            accelerated,
            entry(PieDirection::NorthWest, "shading.material", "Material Preview"),
            entry(PieDirection::NorthEast, OperatorId::VIEW3D_TOGGLE_SHADING.idname(), "Toggle Shading"),
            entry(PieDirection::SouthWest, "overlay", "Overlays"),
            entry(PieDirection::SouthEast, "gizmo", "Gizmos"),
        ],
        radius_points: RADIUS_POINTS,
        threshold_points: THRESHOLD_POINTS,
        confirm_points: 0.0,
        tap_seconds: 0.2,
        recentre_seconds: 0.0,
        opening_key: Some("z".to_owned()),
        opened_seconds: 0.0,
        unfold_seconds: 0.0,
    }
}

fn open_pie(stack: &mut PopupStack, x: f32, y: f32) -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let spec = spec_of(PopupContent::PieMenu(shading_pie()), at(x, y), PopupPlacement::CentredOnAnchor);

    open_in(stack, &mut atlas, spec)?;

    Ok(())
}

fn picked_keys(choices: &[PopupChoice]) -> Vec<&str> {
    choices.iter().map(|choice| choice.control_id.as_str()).collect()
}

#[test]
fn pie_items_sit_around_the_pointer_on_their_directions() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let spec = spec_of(PopupContent::PieMenu(shading_pie()), at(700.0, 450.0), PopupPlacement::CentredOnAnchor);

    open_in(&mut stack, &mut atlas, spec)?;

    let popup = stack.popups().first().ok_or("no popup")?;
    let PopupRegion::PieMenu(pie) = &popup.region else { return Err("not a pie".into()) };

    let centre = pie.centre();
    let rects = pie.item_rects();
    let west = rects.first().ok_or("no west")?;
    let east = rects.get(1).ok_or("no east")?;
    let south = rects.get(2).ok_or("no south")?;
    let north = rects.get(3).ok_or("no north")?;

    assert!((popup.rect.x + centre.x - 700.0).abs() < 0.01 && (popup.rect.y + centre.y - 450.0).abs() < 0.01);
    assert!((west.max_x() - (centre.x - RADIUS_POINTS)).abs() < 0.01, "west item ends at the radius");
    assert!((east.x - (centre.x + RADIUS_POINTS)).abs() < 0.01, "east item starts at the radius");
    assert!(south.y > centre.y + RADIUS_POINTS - 1.0 && north.max_y() < centre.y - RADIUS_POINTS + 1.0);

    Ok(())
}

#[test]
fn pie_near_the_window_edge_shifts_inside_it() -> TestOutcome {
    let mut stack = PopupStack::new();

    open_pie(&mut stack, 5.0, 5.0)?;

    let popup = stack.popups().first().ok_or("no popup")?;
    let shown = popup.rect.inset(8.0);

    assert!(shown.x >= 10.0 - 0.01 && shown.y >= 10.0 - 0.01, "pie {shown:?} keeps the window margin");

    Ok(())
}

#[test]
fn pointing_highlights_and_clicking_runs_the_item() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_pie(&mut stack, 700.0, 450.0)?;

    let moved_reply = stack.respond(&moved(600.0, 450.0), 0.5, &mut atlas);
    let PopupRegion::PieMenu(pie) = &stack.popups().first().ok_or("no popup")?.region else {
        return Err("not a pie".into());
    };

    let highlighted = pie.highlighted().map(|entry| entry.key.clone());
    let pressed_reply = stack.respond(&pressed(600.0, 450.0), 0.6, &mut atlas);

    assert!(moved_reply.redraw && moved_reply.consumed);
    assert_eq!(highlighted.as_deref(), Some("shading.wireframe"));
    assert_eq!(picked_keys(&pressed_reply.choices), vec!["shading.wireframe"]);
    assert!(stack.is_empty() && pressed_reply.frame.is_none());

    Ok(())
}

#[test]
fn clicking_inside_the_threshold_or_on_a_disabled_item_closes_without_running() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_pie(&mut stack, 700.0, 450.0)?;

    let centre_reply = stack.respond(&pressed(702.0, 451.0), 0.5, &mut atlas);

    open_pie(&mut stack, 700.0, 450.0)?;
    stack.respond(&moved(700.0, 560.0), 0.5, &mut atlas);

    let disabled_reply = stack.respond(&pressed(700.0, 560.0), 0.5, &mut atlas);

    assert!(centre_reply.choices.is_empty() && !centre_reply.closed.is_empty());
    assert!(disabled_reply.choices.is_empty() && stack.is_empty());

    Ok(())
}

#[test]
fn digits_accelerators_escape_and_right_click() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_pie(&mut stack, 700.0, 450.0)?;

    let digit = stack.respond(&key("6"), 0.1, &mut atlas);

    open_pie(&mut stack, 700.0, 450.0)?;

    let disabled_digit = stack.respond(&key("2"), 0.1, &mut atlas);
    let accelerator = stack.respond(&key("s"), 0.1, &mut atlas);

    open_pie(&mut stack, 700.0, 450.0)?;

    let escape = stack.respond(&key("escape"), 0.1, &mut atlas);

    open_pie(&mut stack, 700.0, 450.0)?;

    let right = stack.respond(&pressed_with(700.0, 300.0, LogicalPointerButton::Secondary), 0.1, &mut atlas);

    assert_eq!(picked_keys(&digit.choices), vec!["shading.rendered"]);
    assert!(disabled_digit.choices.is_empty() && disabled_digit.closed.is_empty());
    assert_eq!(picked_keys(&accelerator.choices), vec!["shading.solid"]);
    assert!(escape.choices.is_empty() && escape.consumed && !escape.closed.is_empty());
    assert!(right.choices.is_empty() && stack.is_empty());

    Ok(())
}

#[test]
fn releasing_the_opening_key_after_a_drag_runs_the_pointed_item_however_early() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_pie(&mut stack, 700.0, 450.0)?;
    stack.respond(&moved(800.0, 450.0), 0.05, &mut atlas);

    let released = stack.respond(&PopupEvent::KeyReleased { key: "Z".to_owned() }, 0.1, &mut atlas);

    assert_eq!(released.choices.first().map(|choice| &choice.picked), Some(&PickedValue::Pressed));
    assert_eq!(picked_keys(&released.choices), vec!["shading.rendered"]);

    Ok(())
}

#[test]
fn a_quick_tap_keeps_the_pie_open_for_a_click() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let release = PopupEvent::KeyReleased { key: "z".to_owned() };

    open_pie(&mut stack, 700.0, 450.0)?;

    let repeated = stack.respond(&key("z"), 0.05, &mut atlas);
    let tapped = stack.respond(&release, 0.1, &mut atlas);

    stack.respond(&moved(800.0, 450.0), 0.5, &mut atlas);

    let later = stack.respond(&release, 0.6, &mut atlas);
    let clicked = stack.respond(&pressed(800.0, 450.0), 0.7, &mut atlas);

    assert!(repeated.closed.is_empty() && tapped.closed.is_empty() && later.closed.is_empty());
    assert_eq!(picked_keys(&clicked.choices), vec!["shading.rendered"]);

    Ok(())
}

#[test]
fn a_held_key_released_over_nothing_closes_the_pie() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_pie(&mut stack, 700.0, 450.0)?;

    let released = stack.respond(&PopupEvent::KeyReleased { key: "z".to_owned() }, 0.4, &mut atlas);

    assert!(released.choices.is_empty() && !released.closed.is_empty() && stack.is_empty());

    Ok(())
}

#[test]
fn resting_past_the_confirm_distance_runs_the_item() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let mut pie = shading_pie();

    pie.confirm_points = 40.0;

    let spec = spec_of(PopupContent::PieMenu(pie), at(700.0, 450.0), PopupPlacement::CentredOnAnchor);

    open_in(&mut stack, &mut atlas, spec)?;

    let near = stack.respond(&moved(700.0, 420.0), 0.5, &mut atlas);
    let far = stack.respond(&moved(700.0, 390.0), 0.5, &mut atlas);
    let moving = stack.respond(&moved(700.0, 380.0), 0.51, &mut atlas);
    let rested = stack.respond(&PopupEvent::FrameTick, 0.54, &mut atlas);

    assert!(near.choices.is_empty() && far.choices.is_empty() && moving.choices.is_empty());
    assert_eq!(picked_keys(&rested.choices), vec!["shading.solid"]);

    Ok(())
}

#[test]
fn opening_a_pie_menu_lays_out_in_under_half_a_millisecond() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let warm_up = spec_of(PopupContent::PieMenu(shading_pie()), at(700.0, 450.0), PopupPlacement::CentredOnAnchor);
    let mut stack = PopupStack::new();

    open_in(&mut stack, &mut atlas, warm_up)?;
    stack.composed(&mut atlas);

    let runs = 200;
    let started = Instant::now();

    for run in 0..runs {
        let mut stack = PopupStack::new();
        let anchor = at(600.0 + run as f32 % 50.0, 450.0);
        let spec = spec_of(PopupContent::PieMenu(shading_pie()), anchor, PopupPlacement::CentredOnAnchor);

        open_in(&mut stack, &mut atlas, spec)?;

        let composed = stack.composed(&mut atlas).ok_or("nothing composed")?;

        assert!(!composed.items.is_empty());
    }

    let per_open_milliseconds = started.elapsed().as_secs_f64() * 1000.0 / f64::from(runs);

    println!("pie menu open and layout: {per_open_milliseconds:.4} ms");

    assert!(per_open_milliseconds < OPEN_BUDGET_MILLISECONDS, "{per_open_milliseconds} ms per open");

    Ok(())
}

#[test]
fn a_pie_unfolds_over_its_animation_time_on_frame_ticks() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let pie = PieMenuSpec { unfold_seconds: 0.2, ..shading_pie() };
    let (_, opened) = open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::PieMenu(pie), at(700.0, 450.0), PopupPlacement::CentredOnAnchor),
    )?;

    let share_of = |stack: &PopupStack| match stack.popups().first().map(|popup| &popup.region) {
        Some(PopupRegion::PieMenu(pie)) => pie.unfold_share(),
        _ => f32::NAN,
    };
    let at_open = share_of(&stack);
    let halfway = stack.respond(&PopupEvent::FrameTick, 0.1, &mut atlas);
    let half_share = share_of(&stack);
    let done = stack.respond(&PopupEvent::FrameTick, 0.25, &mut atlas);

    assert!(opened.animating && at_open == 0.0);
    assert!(halfway.redraw && halfway.animating && (half_share - 0.75).abs() < 1e-4, "{half_share}");
    assert!(done.redraw && !done.animating && (share_of(&stack) - 1.0).abs() < f32::EPSILON);

    Ok(())
}

#[test]
fn a_pie_that_fits_opens_on_the_pointer_and_one_at_the_left_edge_keeps_the_margin() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_pie(&mut stack, 400.0, 450.0)?;

    let fitted = stack.popups().first().ok_or("no pie")?;
    let PopupRegion::PieMenu(pie) = &fitted.region else { return Err("not a pie".into()) };

    let fitted_centre = (fitted.rect.x + pie.centre().x, fitted.rect.y + pie.centre().y);

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::PieMenu(shading_pie()), at(120.0, 450.0), PopupPlacement::CentredOnAnchor),
    )?;

    let shifted = stack.popups().first().ok_or("no pie")?;
    let PopupRegion::PieMenu(edge_pie) = &shifted.region else { return Err("not a pie".into()) };

    let leftmost = edge_pie.item_rects().iter().map(|rect| rect.x).fold(f32::INFINITY, f32::min);

    assert!((fitted_centre.0 - 400.0).abs() < 0.01 && (fitted_centre.1 - 450.0).abs() < 0.01);
    assert!((shifted.rect.x + leftmost - 10.0).abs() < 0.5, "leftmost item at {}", shifted.rect.x + leftmost);

    Ok(())
}

fn drawn_icons(stack: &mut PopupStack, atlas: &mut GlyphAtlas) -> Vec<String> {
    let Some(composed) = stack.composed(atlas) else { return Vec::new() };

    composed
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Icon(mark) => Some(mark.icon.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn an_entry_with_an_icon_draws_it_where_a_checkmark_would_go() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let mut pie = shading_pie();
    let mut carries_icon =
        entry(PieDirection::West, OperatorId::VIEW3D_SNAP_CURSOR_TO_CENTER.idname(), "Cursor to World Origin");

    carries_icon.icon = Some("CURSOR".to_owned());
    carries_icon.on = true;

    pie.items = vec![carries_icon];

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::PieMenu(pie), at(700.0, 450.0), PopupPlacement::CentredOnAnchor),
    )?;

    let icons = drawn_icons(&mut stack, &mut atlas);

    assert!(icons.iter().any(|icon| icon == "CURSOR"), "the entry's own icon is drawn: {icons:?}");
    assert!(
        !icons.iter().any(|icon| icon == "CHECKBOX_HLT"),
        "the reference draws a checkbox in a pie only where the item names no icon: {icons:?}"
    );

    Ok(())
}

#[test]
fn an_entry_that_is_on_with_no_icon_still_draws_the_checkmark() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let mut pie = shading_pie();
    let mut toggled = entry(PieDirection::West, OperatorId::VIEW3D_TOGGLE_SHADING.idname(), "Wireframe");

    toggled.on = true;
    pie.items = vec![toggled];

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::PieMenu(pie), at(700.0, 450.0), PopupPlacement::CentredOnAnchor),
    )?;

    assert!(drawn_icons(&mut stack, &mut atlas).iter().any(|icon| icon == "CHECKBOX_HLT"));

    Ok(())
}
