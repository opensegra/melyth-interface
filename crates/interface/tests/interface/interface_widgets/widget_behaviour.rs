use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::hit_path::hit_list::{HitAction, HitList, HitTarget, WidgetId, WidgetKind};
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{
    CursorShape, KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent,
};
use melyth_interface::interface_widgets::widget_behaviour::WidgetBehaviour;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const NUMBER_TOLERANCE: f64 = 1e-9;

fn point_at(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn moved_to(x: f32, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerMoved { point: point_at(x, 10.0), modifiers }
}

fn pressed_at(x: f32, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerPressed {
        point: point_at(x, 10.0),
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    }
}

fn released_at(x: f32) -> RegionEvent {
    RegionEvent::PointerReleased {
        point: point_at(x, 10.0),
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    }
}

fn key_pressed(key: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: key.to_owned(), modifiers: KeyModifiers::default() }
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
        tooltip: Some(format!("Tooltip {widget}")),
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

fn number_control() -> PropertyControl {
    PropertyControl::Number { minimum: 0.0, maximum: 1.0, step: 0.1, precision: 3, unit: None, soft_range: None }
}

fn number_hits() -> HitList {
    HitList {
        targets: vec![property_target(
            1,
            WidgetKind::Number,
            number_control(),
            ShownValue::Real(0.0),
            PointRect::new(0.0, 0.0, 200.0, 20.0),
        )]
        .into(),
    }
}

fn set_reals(commands: &[RegionCommand]) -> Vec<(f64, Option<u64>)> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::SetProperty { value: ShownValue::Real(number), gesture, .. } => Some((*number, *gesture)),
            _ => None,
        })
        .collect()
}

#[test]
fn hover_changes_set_redraw_only_when_the_hovered_widget_changes() {
    let hits = HitList {
        targets: vec![
            property_target(
                1,
                WidgetKind::Toggle,
                PropertyControl::Toggle,
                ShownValue::Flag(false),
                PointRect::new(0.0, 0.0, 50.0, 20.0),
            ),
            property_target(
                2,
                WidgetKind::Toggle,
                PropertyControl::Toggle,
                ShownValue::Flag(false),
                PointRect::new(60.0, 0.0, 50.0, 20.0),
            ),
        ]
        .into(),
    };
    let mut behaviour = WidgetBehaviour::new();

    let first = behaviour.respond(&moved_to(10.0, KeyModifiers::default()), &hits);
    let same = behaviour.respond(&moved_to(20.0, KeyModifiers::default()), &hits);
    let second = behaviour.respond(&moved_to(70.0, KeyModifiers::default()), &hits);
    let outside = behaviour.respond(&moved_to(55.0, KeyModifiers::default()), &hits);

    assert!(first.redraw);
    assert_eq!(first.tooltip.as_deref(), Some("Tooltip 1"));
    assert!(!same.redraw);
    assert_eq!(same.tooltip.as_deref(), Some("Tooltip 1"));
    assert!(second.redraw);
    assert!(outside.redraw);
    assert_eq!(behaviour.states().hovered, None);
    assert_eq!(outside.tooltip, None);
    assert_eq!(first.cursor, CursorShape::Arrow);
}

#[test]
fn toggle_click_emits_one_flipped_set_property_on_release() {
    let hits = HitList {
        targets: vec![property_target(
            1,
            WidgetKind::Toggle,
            PropertyControl::Toggle,
            ShownValue::Flag(false),
            PointRect::new(0.0, 0.0, 50.0, 20.0),
        )]
        .into(),
    };
    let mut behaviour = WidgetBehaviour::new();

    let press = behaviour.respond(&pressed_at(10.0, KeyModifiers::default()), &hits);
    let release = behaviour.respond(&released_at(12.0), &hits);

    assert!(press.commands.is_empty());
    assert_eq!(
        release.commands,
        vec![RegionCommand::SetProperty {
            field: "object.property_1".into(),
            value: ShownValue::Flag(true),
            gesture: None
        }]
    );
}

#[test]
fn toggle_released_outside_does_nothing() {
    let hits = HitList {
        targets: vec![property_target(
            1,
            WidgetKind::Toggle,
            PropertyControl::Toggle,
            ShownValue::Flag(false),
            PointRect::new(0.0, 0.0, 50.0, 20.0),
        )]
        .into(),
    };
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed_at(10.0, KeyModifiers::default()), &hits);

    let release = behaviour.respond(&released_at(90.0), &hits);

    assert!(release.commands.is_empty());
}

#[test]
fn number_drag_emits_increasing_values_with_one_gesture_and_clamps() {
    let hits = number_hits();
    let mut behaviour = WidgetBehaviour::new();
    let mut commands = Vec::new();

    commands.extend(behaviour.respond(&pressed_at(10.0, KeyModifiers::default()), &hits).commands);

    let inside_threshold = behaviour.respond(&moved_to(12.0, KeyModifiers::default()), &hits);

    for x in [20.0, 220.0, 520.0, 1020.0, 1520.0] {
        let reply = behaviour.respond(&moved_to(x, KeyModifiers::default()), &hits);

        assert_eq!(reply.cursor, CursorShape::HorizontalResize);
        commands.extend(reply.commands);
    }

    let release = behaviour.respond(&released_at(1520.0), &hits);

    let emitted = set_reals(&commands);

    assert!(inside_threshold.commands.is_empty());
    assert_eq!(emitted.len(), 3);
    assert!((emitted[0].0 - 0.2).abs() < NUMBER_TOLERANCE);
    assert!((emitted[1].0 - 0.5).abs() < NUMBER_TOLERANCE);
    assert!((emitted[2].0 - 1.0).abs() < NUMBER_TOLERANCE);
    assert!(emitted.windows(2).all(|pair| pair[1].0 > pair[0].0));

    let gesture = emitted[0].1;

    assert!(gesture.is_some());
    assert!(emitted.iter().all(|(_, emitted_gesture)| *emitted_gesture == gesture));
    assert!(release.commands.is_empty());
    assert_eq!(behaviour.states().dragging, None);
}

#[test]
fn each_number_drag_gets_a_new_gesture() {
    let hits = number_hits();
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed_at(10.0, KeyModifiers::default()), &hits);
    behaviour.respond(&moved_to(20.0, KeyModifiers::default()), &hits);

    let first = set_reals(&behaviour.respond(&moved_to(22.0, KeyModifiers::default()), &hits).commands);

    behaviour.respond(&released_at(22.0), &hits);
    behaviour.respond(&pressed_at(10.0, KeyModifiers::default()), &hits);
    behaviour.respond(&moved_to(20.0, KeyModifiers::default()), &hits);

    let second = set_reals(&behaviour.respond(&moved_to(22.0, KeyModifiers::default()), &hits).commands);

    assert_ne!(first[0].1, second[0].1);
}

#[test]
fn shift_drag_is_ten_times_finer() {
    let hits = number_hits();
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };
    let mut plain = WidgetBehaviour::new();
    let mut fine = WidgetBehaviour::new();

    plain.respond(&pressed_at(10.0, KeyModifiers::default()), &hits);
    plain.respond(&moved_to(20.0, KeyModifiers::default()), &hits);

    let plain_step = set_reals(&plain.respond(&moved_to(320.0, KeyModifiers::default()), &hits).commands);

    fine.respond(&pressed_at(10.0, shift), &hits);
    fine.respond(&moved_to(20.0, shift), &hits);

    let fine_step = set_reals(&fine.respond(&moved_to(320.0, shift), &hits).commands);

    assert!(
        (plain_step[0].0 - 0.3).abs() < NUMBER_TOLERANCE,
        "a float number button drags 0.01 * step_size per point (interface_handlers.cc:6027)"
    );
    assert!((fine_step[0].0 - 0.03).abs() < NUMBER_TOLERANCE, "and Shift divides the factor by ten");
}

#[test]
fn control_drag_snaps_floats_by_their_soft_range_bucket() {
    let hits = HitList {
        targets: vec![property_target(
            1,
            WidgetKind::Number,
            PropertyControl::Number {
                minimum: 0.0,
                maximum: 100.0,
                step: 0.5,
                precision: 3,
                unit: None,
                soft_range: None,
            },
            ShownValue::Real(0.2),
            PointRect::new(0.0, 0.0, 200.0, 20.0),
        )]
        .into(),
    };
    let control = KeyModifiers { control: true, ..KeyModifiers::default() };
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed_at(100.0, KeyModifiers::default()), &hits);

    let first = set_reals(&behaviour.respond(&moved_to(200.0, control), &hits).commands);
    let reached = set_reals(&behaviour.respond(&moved_to(600.0, control), &hits).commands);

    assert!(
        (first[0].0 - 0.0).abs() < NUMBER_TOLERANCE,
        "numedit_apply_snapf clamps a soft range of 100 to 20, which snaps by ones (interface_handlers.cc:5858)"
    );
    assert!((reached[0].0 - 2.0).abs() < NUMBER_TOLERANCE, "and keeps snapping by ones as the drag goes on");
}

#[test]
fn slider_drag_is_proportional_to_its_width() {
    let hits = HitList {
        targets: vec![property_target(
            1,
            WidgetKind::Slider,
            PropertyControl::Slider { minimum: 0.0, maximum: 10.0, precision: 2, unit: None },
            ShownValue::Real(0.0),
            PointRect::new(0.0, 0.0, 100.0, 20.0),
        )]
        .into(),
    };
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed_at(10.0, KeyModifiers::default()), &hits);
    behaviour.respond(&moved_to(20.0, KeyModifiers::default()), &hits);

    let dragged = set_reals(&behaviour.respond(&moved_to(70.0, KeyModifiers::default()), &hits).commands);

    assert!((dragged[0].0 - 5.0).abs() < NUMBER_TOLERANCE);
}

#[test]
fn click_on_number_starts_editing_and_return_commits_a_parsed_real() {
    let hits = number_hits();
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed_at(100.0, KeyModifiers::default()), &hits);

    let release = behaviour.respond(&released_at(100.0), &hits);
    let editing = behaviour.states().editing.clone();

    behaviour.respond(&RegionEvent::TextTyped { text: "0.75".to_owned() }, &hits);

    let hover_cursor = behaviour.respond(&moved_to(30.0, KeyModifiers::default()), &hits).cursor;
    let commit = behaviour.respond(&key_pressed("return"), &hits);

    assert_eq!(release.commands, vec![RegionCommand::StartTextEditing { control_id: "control.1".to_owned() }]);
    assert_eq!(editing.widget, Some(WidgetId(1)));
    assert_eq!(editing.text, "0.0");
    assert_eq!(editing.selection_start_chars, Some(0));
    assert_eq!(editing.cursor_chars, 3);
    assert_eq!(hover_cursor, CursorShape::Text);
    assert_eq!(
        commit.commands,
        vec![
            RegionCommand::SetProperty {
                field: "object.property_1".into(),
                value: ShownValue::Real(0.75),
                gesture: None
            },
            RegionCommand::EndTextEditing,
        ]
    );
    assert_eq!(behaviour.states().editing.widget, None);
}

#[test]
fn text_editing_keys_move_delete_and_escape_cancels() {
    let hits = number_hits();
    let mut behaviour = WidgetBehaviour::new();
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };

    behaviour.respond(&pressed_at(100.0, KeyModifiers::default()), &hits);
    behaviour.respond(&released_at(100.0), &hits);
    behaviour.respond(&RegionEvent::TextTyped { text: "1234".to_owned() }, &hits);
    behaviour.respond(&key_pressed("left"), &hits);
    behaviour.respond(&key_pressed("delete"), &hits);
    behaviour.respond(&key_pressed("home"), &hits);
    behaviour.respond(&key_pressed("forward_delete"), &hits);
    behaviour.respond(&RegionEvent::KeyPressed { key: "end".to_owned(), modifiers: shift }, &hits);

    let selected = behaviour.states().editing.clone();

    behaviour.respond(&RegionEvent::TextTyped { text: "9".to_owned() }, &hits);

    let typed = behaviour.states().editing.text.clone();
    let cancel = behaviour.respond(&key_pressed("escape"), &hits);

    assert_eq!(selected.text, "24");
    assert_eq!(selected.selection_start_chars, Some(0));
    assert_eq!(selected.cursor_chars, 2);
    assert_eq!(typed, "9");
    assert_eq!(cancel.commands, vec![RegionCommand::EndTextEditing]);
}

#[test]
fn press_outside_the_edited_field_commits() {
    let mut hits = number_hits();

    hits.targets.push(property_target(
        2,
        WidgetKind::Toggle,
        PropertyControl::Toggle,
        ShownValue::Flag(false),
        PointRect::new(300.0, 0.0, 50.0, 20.0),
    ));

    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed_at(100.0, KeyModifiers::default()), &hits);
    behaviour.respond(&released_at(100.0), &hits);
    behaviour.respond(&RegionEvent::TextTyped { text: "5".to_owned() }, &hits);

    let outside = behaviour.respond(&pressed_at(310.0, KeyModifiers::default()), &hits);

    assert_eq!(
        outside.commands,
        vec![
            RegionCommand::SetProperty {
                field: "object.property_1".into(),
                value: ShownValue::Real(1.0),
                gesture: None
            },
            RegionCommand::EndTextEditing,
        ]
    );
}

#[test]
fn whole_number_editing_commits_a_whole() {
    let hits = HitList {
        targets: vec![property_target(
            1,
            WidgetKind::Number,
            PropertyControl::Number {
                minimum: 0.0,
                maximum: 100.0,
                step: 1.0,
                precision: 0,
                unit: None,
                soft_range: None,
            },
            ShownValue::Whole(4),
            PointRect::new(0.0, 0.0, 200.0, 20.0),
        )]
        .into(),
    };
    let mut behaviour = WidgetBehaviour::new();

    behaviour.respond(&pressed_at(100.0, KeyModifiers::default()), &hits);
    behaviour.respond(&released_at(100.0), &hits);

    let text = behaviour.states().editing.text.clone();

    behaviour.respond(&RegionEvent::TextTyped { text: "42".to_owned() }, &hits);

    let commit = behaviour.respond(&key_pressed("return"), &hits);

    assert_eq!(text, "4");
    assert_eq!(
        commit.commands[0],
        RegionCommand::SetProperty { field: "object.property_1".into(), value: ShownValue::Whole(42), gesture: None }
    );
}

#[test]
fn choice_press_opens_a_menu_and_menu_chosen_sets_it() {
    let options = vec![
        ChoiceOption {
            identifier: "LINEAR".to_owned(),
            label: "Linear".to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        },
        ChoiceOption {
            identifier: "CUBIC".to_owned(),
            label: "Cubic".to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        },
    ];
    let rect = PointRect::new(0.0, 0.0, 120.0, 20.0);
    let hits = HitList {
        targets: vec![property_target(
            1,
            WidgetKind::Menu,
            PropertyControl::Choice { options: options.clone(), expanded: false },
            ShownValue::Choice("LINEAR".to_owned()),
            rect,
        )]
        .into(),
    };
    let mut behaviour = WidgetBehaviour::new();

    let press = behaviour.respond(&pressed_at(10.0, KeyModifiers::default()), &hits);

    behaviour.respond(&released_at(10.0), &hits);

    let chosen = behaviour.respond(
        &RegionEvent::MenuChosen { control_id: "control.1".to_owned(), choice: MenuChoice::Value("CUBIC".to_owned()) },
        &hits,
    );

    assert_eq!(
        press.commands,
        vec![RegionCommand::OpenMenu { control_id: "control.1".to_owned(), options, below: rect }]
    );
    assert_eq!(
        chosen.commands,
        vec![RegionCommand::SetProperty {
            field: "object.property_1".into(),
            value: ShownValue::Choice("CUBIC".to_owned()),
            gesture: None
        }]
    );
}

#[test]
fn expanded_choice_button_sets_its_option_on_press() {
    let options = vec![
        ChoiceOption { identifier: "X".to_owned(), label: "X".to_owned(), icon: None, tooltip: None, arrives: None },
        ChoiceOption { identifier: "Y".to_owned(), label: "Y".to_owned(), icon: None, tooltip: None, arrives: None },
    ];
    let mut target = property_target(
        1,
        WidgetKind::Tab,
        PropertyControl::Choice { options, expanded: true },
        ShownValue::Choice("X".to_owned()),
        PointRect::new(0.0, 0.0, 40.0, 20.0),
    );

    if let HitAction::SetProperty { element, .. } = &mut target.action {
        *element = Some(1);
    }

    let hits = HitList { targets: vec![target].into() };
    let mut behaviour = WidgetBehaviour::new();

    let press = behaviour.respond(&pressed_at(10.0, KeyModifiers::default()), &hits);

    assert_eq!(
        press.commands,
        vec![RegionCommand::SetProperty {
            field: "object.property_1".into(),
            value: ShownValue::Choice("Y".to_owned()),
            gesture: None
        }]
    );
}

#[test]
fn panel_header_toggles_on_press_and_button_runs_on_release() {
    let hits = HitList {
        targets: vec![
            HitTarget {
                rect: PointRect::new(0.0, 0.0, 200.0, 20.0),
                widget: WidgetId(1),
                kind: WidgetKind::PanelHeader,
                control_id: "panel.transform".to_owned(),
                tooltip: None,
                action: HitAction::TogglePanel { id: "transform".to_owned() },
                enabled: true,
                ..HitTarget::default()
            },
            HitTarget {
                rect: PointRect::new(250.0, 0.0, 50.0, 20.0),
                widget: WidgetId(2),
                kind: WidgetKind::Button,
                control_id: "operator.apply".to_owned(),
                tooltip: None,
                action: HitAction::RunOperator {
                    operation: PressedOperation::of_operator(OperatorId::OBJECT_TRANSFORM_APPLY),
                },
                enabled: true,
                ..HitTarget::default()
            },
        ]
        .into(),
    };
    let mut behaviour = WidgetBehaviour::new();

    let header_press = behaviour.respond(&pressed_at(10.0, KeyModifiers::default()), &hits);
    let header_release = behaviour.respond(&released_at(10.0), &hits);
    let button_press = behaviour.respond(&pressed_at(260.0, KeyModifiers::default()), &hits);
    let button_release = behaviour.respond(&released_at(260.0), &hits);

    assert_eq!(header_press.commands, vec![RegionCommand::TogglePanel { id: "transform".to_owned() }]);
    assert!(header_release.commands.is_empty());
    assert!(button_press.commands.is_empty());
    assert_eq!(
        button_release.commands,
        vec![RegionCommand::RunOperator {
            operation: PressedOperation::of_operator(OperatorId::OBJECT_TRANSFORM_APPLY)
        }]
    );
}

#[test]
fn disabled_targets_are_never_hovered_or_activated() {
    let mut target = property_target(
        1,
        WidgetKind::Toggle,
        PropertyControl::Toggle,
        ShownValue::Flag(false),
        PointRect::new(0.0, 0.0, 50.0, 20.0),
    );

    target.enabled = false;

    let mut number = property_target(
        2,
        WidgetKind::Number,
        number_control(),
        ShownValue::Real(0.0),
        PointRect::new(60.0, 0.0, 50.0, 20.0),
    );

    number.enabled = false;

    let hits = HitList { targets: vec![target, number].into() };
    let mut behaviour = WidgetBehaviour::new();

    let hover = behaviour.respond(&moved_to(10.0, KeyModifiers::default()), &hits);
    let press = behaviour.respond(&pressed_at(10.0, KeyModifiers::default()), &hits);
    let release = behaviour.respond(&released_at(10.0), &hits);

    behaviour.respond(&pressed_at(70.0, KeyModifiers::default()), &hits);

    let drag = behaviour.respond(&moved_to(100.0, KeyModifiers::default()), &hits);
    let number_release = behaviour.respond(&released_at(100.0), &hits);

    assert!(!hover.redraw);
    assert_eq!(hover.tooltip, None);
    assert_eq!(behaviour.states().hovered, None);
    assert!(press.commands.is_empty());
    assert!(release.commands.is_empty());
    assert!(drag.commands.is_empty());
    assert!(number_release.commands.is_empty());
    assert_eq!(behaviour.states().editing.widget, None);
}

#[test]
fn scrolling_accumulates_for_the_caller() {
    let hits = HitList::default();
    let mut behaviour = WidgetBehaviour::new();

    let reply = behaviour
        .respond(&RegionEvent::Scrolled { point: point_at(0.0, 0.0), delta_x_points: 0.0, delta_y_points: 4.0 }, &hits);

    behaviour
        .respond(&RegionEvent::Scrolled { point: point_at(0.0, 0.0), delta_x_points: 0.0, delta_y_points: 2.5 }, &hits);

    assert!(reply.redraw);
    assert!((behaviour.take_scroll() - 6.5).abs() < 1e-6);
    assert_eq!(behaviour.take_scroll(), 0.0);
}

#[test]
fn the_clear_button_of_a_set_id_pointer_clears_it_on_release() {
    let control = PropertyControl::IdPointer { placeholder: "Scene".to_owned(), icon: "SCENE_DATA".to_owned() };
    let current = ShownValue::Text("Backdrop".to_owned());
    let field = property_target(
        1,
        WidgetKind::TextField,
        control.clone(),
        current.clone(),
        PointRect::new(0.0, 0.0, 80.0, 20.0),
    );
    let mut clear = property_target(2, WidgetKind::Button, control, current, PointRect::new(80.0, 0.0, 20.0, 20.0));

    clear.action = HitAction::SetProperty {
        field: "object.property_1".into(),
        control: PropertyControl::IdPointer { placeholder: "Scene".to_owned(), icon: "SCENE_DATA".to_owned() },
        current: ShownValue::Text("Backdrop".to_owned()),
        element: Some(1),
    };

    let hits = HitList { targets: vec![field, clear].into() };
    let mut behaviour = WidgetBehaviour::new();

    let press = behaviour.respond(&pressed_at(90.0, KeyModifiers::default()), &hits);
    let release = behaviour.respond(&released_at(90.0), &hits);

    assert!(press.commands.is_empty());
    assert_eq!(
        release.commands,
        vec![RegionCommand::SetProperty {
            field: "object.property_1".into(),
            value: ShownValue::Text(String::new()),
            gesture: None
        }]
    );
}

#[test]
fn a_clicked_button_shows_no_tooltip_until_the_pointer_passes_the_drag_threshold() {
    let hits = HitList {
        targets: vec![HitTarget {
            rect: PointRect::new(0.0, 0.0, 50.0, 20.0),
            widget: WidgetId(1),
            kind: WidgetKind::Button,
            control_id: OperatorId::SCREEN_ANIMATION_PLAY.idname().to_owned(),
            tooltip: Some("Play Animation".to_owned()),
            action: HitAction::RunOperator {
                operation: PressedOperation::of_operator(OperatorId::SCREEN_ANIMATION_PLAY),
            },
            enabled: true,
            ..HitTarget::default()
        }]
        .into(),
    };
    let mut behaviour = WidgetBehaviour::new();

    let hovered = behaviour.respond(&moved_to(10.0, KeyModifiers::default()), &hits);

    behaviour.respond(&pressed_at(10.0, KeyModifiers::default()), &hits);

    let released = behaviour.respond(&released_at(10.0), &hits);
    let still = behaviour.respond(&moved_to(10.0, KeyModifiers::default()), &hits);
    let nudged = behaviour.respond(&moved_to(12.0, KeyModifiers::default()), &hits);
    let moved = behaviour.respond(&moved_to(16.0, KeyModifiers::default()), &hits);

    assert_eq!(hovered.tooltip.as_deref(), Some("Play Animation"));
    assert_eq!(released.tooltip, None);
    assert_eq!(still.tooltip, None);
    assert_eq!(
        nudged.tooltip, None,
        "blocks_set_tooltips re-enables only past the drag threshold (interface_handlers.cc:10488)"
    );
    assert_eq!(moved.tooltip.as_deref(), Some("Play Animation"));
}

#[test]
fn a_click_right_after_a_long_hover_reaches_its_button() {
    let hits = HitList {
        targets: vec![HitTarget {
            rect: PointRect::new(0.0, 0.0, 50.0, 20.0),
            widget: WidgetId(1),
            kind: WidgetKind::Button,
            control_id: OperatorId::SCREEN_ANIMATION_PLAY.idname().to_owned(),
            tooltip: Some("Play Animation".to_owned()),
            action: HitAction::RunOperator {
                operation: PressedOperation::of_operator(OperatorId::SCREEN_ANIMATION_PLAY),
            },
            enabled: true,
            ..HitTarget::default()
        }]
        .into(),
    };
    let mut behaviour = WidgetBehaviour::new();

    for _ in 0..120 {
        behaviour.respond(&moved_to(10.0, KeyModifiers::default()), &hits);
    }

    let pressed = behaviour.respond(&pressed_at(10.0, KeyModifiers::default()), &hits);
    let released = behaviour.respond(&released_at(10.0), &hits);

    assert!(pressed.commands.is_empty());
    assert_eq!(
        released.commands,
        vec![RegionCommand::RunOperator {
            operation: PressedOperation::of_operator(OperatorId::SCREEN_ANIMATION_PLAY)
        }]
    );
}

#[test]
fn colours_picked_in_one_opening_are_one_gesture_and_keep_the_channel_count() {
    let swatch = property_target(
        1,
        WidgetKind::Colour,
        PropertyControl::Colour { has_alpha: false },
        ShownValue::Reals(vec![0.1, 0.2, 0.3]),
        PointRect::new(0.0, 0.0, 100.0, 20.0),
    );
    let hits = HitList { targets: vec![swatch] };
    let mut behaviour = WidgetBehaviour::new();
    let picked = |behaviour: &mut WidgetBehaviour, green: f32| {
        let chosen =
            RegionEvent::ColourChosen { control_id: "control.1".to_owned(), colour: Rgba::new(0.0, green, 0.0, 1.0) };

        match behaviour.respond(&chosen, &hits).commands.as_slice() {
            [RegionCommand::SetProperty { value: ShownValue::Reals(channels), gesture, .. }] => {
                (channels.clone(), *gesture)
            }
            other => panic!("one color is set: {other:?}"),
        }
    };

    let (channels, first) = picked(&mut behaviour, 1.0);
    let (_, second) = picked(&mut behaviour, 0.5);

    behaviour.respond(&RegionEvent::MenuDismissed { control_id: "control.1".to_owned() }, &hits);

    let (_, reopened) = picked(&mut behaviour, 0.25);

    assert_eq!(channels, vec![0.0, 1.0, 0.0]);
    assert!(first.is_some());
    assert_eq!(first, second);
    assert_ne!(first, reopened);
}
