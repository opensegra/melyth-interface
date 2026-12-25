use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::hit_path::hit_list::{HitAction, HitList, HitTarget, WidgetId, WidgetKind};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{
    CursorShape, KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent,
};
use melyth_interface::interface_widgets::number_step_zones::{NumberZone, step_handle_width_points, zone_at};
use melyth_interface::interface_widgets::text_editing::selected_char_range;
use melyth_interface::interface_widgets::widget_behaviour::WidgetBehaviour;

const NUMBER_TOLERANCE: f64 = 1e-9;

fn point_at(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn moved(x: f32, y: f32, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerMoved { point: point_at(x, y), modifiers }
}

fn pressed(x: f32, y: f32, modifiers: KeyModifiers, clicks: u8) -> RegionEvent {
    RegionEvent::PointerPressed { point: point_at(x, y), button: LogicalPointerButton::Primary, modifiers, clicks }
}

fn pressed_with(x: f32, y: f32, button: LogicalPointerButton) -> RegionEvent {
    RegionEvent::PointerPressed { point: point_at(x, y), button, modifiers: KeyModifiers::default(), clicks: 1 }
}

fn released(x: f32, y: f32) -> RegionEvent {
    RegionEvent::PointerReleased {
        point: point_at(x, y),
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    }
}

fn key(name: &str, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers }
}

fn property_target(
    widget: u32,
    kind: WidgetKind,
    control: PropertyControl,
    current: ShownValue,
    rect: PointRect,
) -> HitTarget {
    HitTarget {
        rect,
        widget: WidgetId(widget),
        kind,
        control_id: format!("control.{widget}"),
        tooltip: None,
        action: HitAction::SetProperty {
            field: format!("object.property_{widget}").into(),
            control,
            current,
            element: None,
        },
        enabled: true,
        ..HitTarget::default()
    }
}

fn half_number() -> HitList {
    HitList {
        targets: vec![property_target(
            1,
            WidgetKind::Number,
            PropertyControl::Number {
                minimum: 0.0,
                maximum: 1.0,
                step: 0.1,
                precision: 3,
                unit: None,
                soft_range: None,
            },
            ShownValue::Real(0.5),
            PointRect::new(0.0, 0.0, 200.0, 20.0),
        )]
        .into(),
    }
}

fn set_reals(commands: &[RegionCommand]) -> Vec<f64> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::SetProperty { value: ShownValue::Real(number), .. } => Some(*number),
            _ => None,
        })
        .collect()
}

fn set_wholes(commands: &[RegionCommand]) -> Vec<i64> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::SetProperty { value: ShownValue::Whole(number), .. } => Some(*number),
            _ => None,
        })
        .collect()
}

#[test]
fn a_drag_starts_on_either_axis() {
    let hits = half_number();
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed(100.0, 10.0, KeyModifiers::default(), 1), &hits);

    let sideways = behaviour.respond(&moved(102.0, 10.0, KeyModifiers::default()), &hits);
    let downwards = behaviour.respond(&moved(102.0, 24.0, KeyModifiers::default()), &hits);

    assert!(sideways.commands.is_empty(), "two points on one axis is under U.drag_threshold_mouse");
    assert!(
        downwards.commands.is_empty(),
        "the move that passes the threshold only re-anchors the drag, it changes nothing yet"
    );

    let dragged = set_reals(&behaviour.respond(&moved(202.0, 24.0, KeyModifiers::default()), &hits).commands);

    assert!(
        (dragged[0] - 0.6).abs() < NUMBER_TOLERANCE,
        "WM_event_drag_test_with_delta compares both axes (wm_event_query.cc:431)"
    );
}

#[test]
fn a_release_inside_the_threshold_applies_at_the_press_point() {
    let hits = HitList {
        targets: vec![HitTarget {
            rect: PointRect::new(0.0, 0.0, 50.0, 20.0),
            widget: WidgetId(1),
            kind: WidgetKind::Button,
            control_id: "object.apply".to_owned(),
            tooltip: None,
            action: HitAction::RunOperator {
                operation: PressedOperation::of_operator(OperatorId::OBJECT_TRANSFORM_APPLY),
            },
            enabled: true,
            ..HitTarget::default()
        }]
        .into(),
    };
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed(48.0, 10.0, KeyModifiers::default(), 1), &hits);

    let drifted = behaviour.respond(&released(51.0, 10.0), &hits);

    assert_eq!(
        drifted.commands,
        vec![RegionCommand::RunOperator {
            operation: PressedOperation::of_operator(OperatorId::OBJECT_TRANSFORM_APPLY)
        }],
        "the release is re-sent as KM_CLICK at the press position (wm_event_system.cc:3805)"
    );
}

#[test]
fn a_number_field_steps_in_its_side_zones_and_edits_text_in_the_middle() {
    let hits = half_number();
    let rect = PointRect::new(0.0, 0.0, 200.0, 20.0);
    let mut left = WidgetBehaviour::new();
    let mut right = WidgetBehaviour::new();
    let mut middle = WidgetBehaviour::new();

    assert!((step_handle_width_points(rect) - 14.0).abs() < 0.01, "handle_width is min(width / 3, height * 0.7)");
    assert_eq!(zone_at(rect, point_at(5.0, 10.0)), NumberZone::StepsDown);
    assert_eq!(zone_at(rect, point_at(195.0, 10.0)), NumberZone::StepsUp);

    left.respond(&pressed(5.0, 10.0, KeyModifiers::default(), 1), &hits);

    let stepped_down = set_reals(&left.respond(&released(5.0, 10.0), &hits).commands);

    right.respond(&pressed(195.0, 10.0, KeyModifiers::default(), 1), &hits);

    let stepped_up = set_reals(&right.respond(&released(195.0, 10.0), &hits).commands);

    middle.respond(&pressed(100.0, 10.0, KeyModifiers::default(), 1), &hits);

    let edited = middle.respond(&released(100.0, 10.0), &hits);

    assert!(
        (stepped_down[0] - 0.499).abs() < NUMBER_TOLERANCE,
        "a float steps by step_size * UI_PRECISION_FLOAT_SCALE (interface_handlers.cc:6427)"
    );
    assert!((stepped_up[0] - 0.501).abs() < NUMBER_TOLERANCE);
    assert_eq!(edited.commands, vec![RegionCommand::StartTextEditing { control_id: "control.1".to_owned() }]);
}

#[test]
fn control_and_the_wheel_step_the_number_under_the_pointer() {
    let hits = half_number();
    let mut behaviour = WidgetBehaviour::new();
    let control = KeyModifiers { control: true, ..KeyModifiers::default() };
    let stepped = behaviour.respond(
        &RegionEvent::ModifiedScroll {
            point: point_at(100.0, 10.0),
            delta_x_points: 0.0,
            delta_y_points: 1.0,
            modifiers: control,
        },
        &hits,
    );

    assert!(
        (set_reals(&stepped.commands)[0] - 0.501).abs() < NUMBER_TOLERANCE,
        "Ctrl and the wheel step a number button (interface_handlers.cc:6268)"
    );
    assert_eq!(behaviour.take_scroll(), 0.0, "a stepped wheel is not also a scroll");
}

#[test]
fn escape_and_a_secondary_press_both_restore_the_pressed_value() {
    let hits = half_number();
    let mut escaped = WidgetBehaviour::new();
    let mut right_pressed = WidgetBehaviour::new();

    for behaviour in [&mut escaped, &mut right_pressed] {
        behaviour.respond(&pressed(100.0, 10.0, KeyModifiers::default(), 1), &hits);
        behaviour.respond(&moved(200.0, 10.0, KeyModifiers::default()), &hits);
        behaviour.respond(&moved(400.0, 10.0, KeyModifiers::default()), &hits);
    }

    let by_escape = set_reals(&escaped.respond(&key("escape", KeyModifiers::default()), &hits).commands);
    let secondary = pressed_with(400.0, 10.0, LogicalPointerButton::Secondary);
    let by_right = set_reals(&right_pressed.respond(&secondary, &hits).commands);

    assert!((by_escape[0] - 0.5).abs() < NUMBER_TOLERANCE);
    assert!(
        (by_right[0] - 0.5).abs() < NUMBER_TOLERANCE,
        "ELEM(event->type, EVT_ESCKEY, RIGHTMOUSE) cancels a number edit (interface_handlers.cc:6316)"
    );
}

#[test]
fn the_minus_key_negates_the_dragged_number() {
    let hits = half_number();
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed(100.0, 10.0, KeyModifiers::default(), 1), &hits);

    let negated = set_reals(&behaviour.respond(&key("-", KeyModifiers::default()), &hits).commands);

    assert!(
        (negated[0] + 0.5).abs() < NUMBER_TOLERANCE,
        "EVT_MINUSKEY negates the value and exits (interface_handlers.cc:6297)"
    );
}

#[test]
fn a_slider_in_fine_mode_remaps_the_pointer_by_a_twentieth() {
    let hits = HitList {
        targets: vec![property_target(
            1,
            WidgetKind::Slider,
            PropertyControl::Slider { minimum: 0.0, maximum: 100.0, precision: 2, unit: None },
            ShownValue::Real(0.0),
            PointRect::new(0.0, 0.0, 100.0, 20.0),
        )]
        .into(),
    };
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed(10.0, 10.0, KeyModifiers::default(), 1), &hits);
    behaviour.respond(&moved(20.0, 10.0, shift), &hits);

    let fine = set_reals(&behaviour.respond(&moved(120.0, 10.0, shift), &hits).commands);

    assert!(
        (fine[0] - 5.0).abs() < NUMBER_TOLERANCE,
        "mouse_scale_warp_factor is 0.05 under Shift (interface_handlers.cc:693)"
    );
}

#[test]
fn a_whole_slider_snaps_to_tens_rather_than_rounding() {
    let hits = HitList {
        targets: vec![property_target(
            1,
            WidgetKind::Slider,
            PropertyControl::Slider { minimum: 0.0, maximum: 100.0, precision: 0, unit: None },
            ShownValue::Whole(0),
            PointRect::new(0.0, 0.0, 100.0, 20.0),
        )]
        .into(),
    };
    let control = KeyModifiers { control: true, ..KeyModifiers::default() };
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed(10.0, 10.0, KeyModifiers::default(), 1), &hits);
    behaviour.respond(&moved(20.0, 10.0, control), &hits);

    let snapped = set_wholes(&behaviour.respond(&moved(67.0, 10.0, control), &hits).commands);

    assert_eq!(snapped, vec![40], "numedit_but_SLI snaps an int to 10 * (temp / 10) (interface_handlers.cc:6576)");
}

#[test]
fn a_double_click_in_an_edited_field_selects_the_word_under_the_cursor() {
    let hits = HitList {
        targets: vec![property_target(
            1,
            WidgetKind::TextField,
            PropertyControl::Text,
            ShownValue::Text("Backdrop top".to_owned()),
            PointRect::new(0.0, 0.0, 200.0, 20.0),
        )]
        .into(),
    };
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed(100.0, 10.0, KeyModifiers::default(), 1), &hits);
    behaviour.respond(&pressed(100.0, 10.0, KeyModifiers::default(), 2), &hits);

    assert_eq!(
        selected_char_range(&behaviour.states().editing),
        Some((9, 12)),
        "a double click selects the word through BLI_str_cursor_step_bounds_utf8 (interface_handlers.cc:4222)"
    );
}

#[test]
fn word_and_whole_string_jumps_follow_their_modifiers() {
    let hits = HitList {
        targets: vec![property_target(
            1,
            WidgetKind::TextField,
            PropertyControl::Text,
            ShownValue::Text("Hello big world".to_owned()),
            PointRect::new(0.0, 0.0, 200.0, 20.0),
        )]
        .into(),
    };
    let option = KeyModifiers { option: true, ..KeyModifiers::default() };
    let command = KeyModifiers { command: true, ..KeyModifiers::default() };
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed(100.0, 10.0, KeyModifiers::default(), 1), &hits);
    behaviour.respond(&key("left", option), &hits);

    let word = behaviour.states().editing.cursor_chars;

    behaviour.respond(&key("left", command), &hits);

    let all = behaviour.states().editing.cursor_chars;

    assert_eq!(word, 10, "Alt jumps by STRCUR_JUMP_DELIM (interface_handlers.cc, textedit_jump_type_from_event)");
    assert_eq!(all, 0, "and Cmd jumps by STRCUR_JUMP_ALL");
}

#[test]
fn an_edited_field_undoes_and_redoes_its_own_steps() {
    let hits = half_number();
    let command = KeyModifiers { command: true, ..KeyModifiers::default() };
    let redo = KeyModifiers { command: true, shift: true, ..KeyModifiers::default() };
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed(100.0, 10.0, KeyModifiers::default(), 1), &hits);
    behaviour.respond(&released(100.0, 10.0), &hits);
    behaviour.respond(&RegionEvent::TextTyped { text: "9".to_owned() }, &hits);

    let typed = behaviour.states().editing.text.clone();

    behaviour.respond(&key("z", command), &hits);

    let undone = behaviour.states().editing.text.clone();

    behaviour.respond(&key("z", redo), &hits);

    assert_eq!(typed, "9");
    assert_eq!(undone, "0.5", "textedit_undo walks a per-field stack (interface_handlers.cc:4429)");
    assert_eq!(behaviour.states().editing.text, "9", "and Shift redoes the step");
}

#[test]
fn tab_commits_the_field_and_starts_editing_the_next_one() {
    let hits = HitList {
        targets: vec![
            property_target(
                1,
                WidgetKind::TextField,
                PropertyControl::Text,
                ShownValue::Text("first".to_owned()),
                PointRect::new(0.0, 0.0, 100.0, 20.0),
            ),
            property_target(
                2,
                WidgetKind::TextField,
                PropertyControl::Text,
                ShownValue::Text("second".to_owned()),
                PointRect::new(0.0, 20.0, 100.0, 20.0),
            ),
        ]
        .into(),
    };
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed(50.0, 10.0, KeyModifiers::default(), 1), &hits);

    let tabbed = behaviour.respond(&key("tab", KeyModifiers::default()), &hits);

    assert_eq!(
        tabbed.commands.last(),
        Some(&RegionCommand::StartTextEditing { control_id: "control.2".to_owned() }),
        "EVT_TABKEY commits and activates the next button (interface_handlers.cc:4397)"
    );
    assert!(
        tabbed.commands.contains(&RegionCommand::EndTextEditing),
        "and the field it leaves is committed, not abandoned"
    );
}

#[test]
fn a_hovered_number_field_shows_its_drag_affordance_before_any_press() {
    let hits = half_number();
    let mut behaviour = WidgetBehaviour::new();
    let middle = behaviour.respond(&moved(100.0, 10.0, KeyModifiers::default()), &hits).cursor;
    let zone = behaviour.respond(&moved(5.0, 10.0, KeyModifiers::default()), &hits).cursor;

    assert_eq!(
        middle,
        CursorShape::HorizontalResize,
        "numedit_set_active sets WM_CURSOR_X_MOVE over the middle on hover (interface_handlers.cc:6221)"
    );
    assert_eq!(zone, CursorShape::Arrow, "and WM_CURSOR_DEFAULT over a step zone");
}
