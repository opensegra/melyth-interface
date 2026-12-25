use melyth_interface::popup::form_region::{NUMBER_ARROW_POINTS, NUMBER_DRAG_POINTS_PER_STEP};
use melyth_interface::popup::form_rows::{ChoiceCondition, FormButton, FormOption, FormRow, FormSpec};
use melyth_interface::popup::popup_geometry::{ANCHOR_OVERLAP_POINTS, PopupPlacement, SpecRect};
use melyth_interface::popup::popup_region::PopupRegion;
use melyth_interface::popup::popup_reply::PickedValue;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;

use crate::support::typed;
use crate::support::{
    TestOutcome, at, key, load_system_atlas, moved, open_in, pressed, released, spec_of, target_centre,
};

fn button(key: &str, label: &str, default: bool) -> FormButton {
    FormButton {
        key: key.to_owned(),
        label: label.to_owned(),
        enabled: true,
        default,
        closes: true,
        disabled_while: None,
    }
}

fn confirmation() -> FormSpec {
    FormSpec {
        title: None,
        rows: vec![
            FormRow::Text { text: "Delete 3 objects?".to_owned(), secondary: false },
            FormRow::Buttons { buttons: vec![button("cancel", "Cancel", false), button("confirm", "Delete", true)] },
        ],
        width_points: None,
    }
}

fn option(identifier: &str, label: &str) -> FormOption {
    FormOption { identifier: identifier.to_owned(), label: label.to_owned(), enabled: true }
}

fn playback_panel() -> FormSpec {
    FormSpec {
        title: None,
        rows: vec![
            FormRow::Choice {
                key: "scene.sync_mode".to_owned(),
                label: Some("Sync".to_owned()),
                options: vec![option("NONE", "Play Every Frame"), option("FRAME_DROP", "Frame Dropping")],
                current: "NONE".to_owned(),
                segmented: false,
                enabled: true,
            },
            FormRow::Heading { text: "Playback".to_owned() },
            FormRow::Toggle {
                key: "scene.show_subframe".to_owned(),
                label: "Subframes".to_owned(),
                on: false,
                enabled: true,
                arrives: None,
            },
            FormRow::Choice {
                key: "scene.time_jump_unit".to_owned(),
                label: Some("Jump Unit".to_owned()),
                options: vec![option("FRAME", "Frame"), option("SECOND", "Second")],
                current: "FRAME".to_owned(),
                segmented: true,
                enabled: true,
            },
            FormRow::Number {
                key: "scene.time_jump_delta".to_owned(),
                label: "Delta".to_owned(),
                number: 1.0,
                step: 0.1,
                minimum: Some(0.0),
                maximum: Some(2.0),
                integer: false,
                precision: 1,
                enabled: true,
                arrives: None,
            },
        ],
        width_points: None,
    }
}

fn button_anchor() -> SpecRect {
    SpecRect { x: 300.0, y: 600.0, width: 80.0, height: 20.0 }
}

#[test]
fn a_confirmation_runs_its_default_button_on_return_and_cancels_on_escape() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(confirmation()), at(500.0, 400.0), PopupPlacement::CentredOnAnchor),
    )?;

    let returned = stack.respond(&key("return"), 0.0, &mut atlas);

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(confirmation()), at(500.0, 400.0), PopupPlacement::CentredOnAnchor),
    )?;

    let cancel = target_centre(&mut stack, &mut atlas, "cancel")?;
    let cancelled = stack.respond(&pressed(cancel.x, cancel.y), 0.0, &mut atlas);

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(confirmation()), at(500.0, 400.0), PopupPlacement::CentredOnAnchor),
    )?;

    let escaped = stack.respond(&key("escape"), 0.0, &mut atlas);

    assert_eq!(returned.choices.first().map(|choice| choice.control_id.as_str()), Some("confirm"));
    assert_eq!(cancelled.choices.first().map(|choice| choice.control_id.as_str()), Some("cancel"));
    assert!(escaped.choices.is_empty() && stack.is_empty());

    Ok(())
}

#[test]
fn a_settings_popover_opens_below_its_button_and_toggles_in_place() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(playback_panel()), button_anchor(), PopupPlacement::BelowAnchor),
    )?;

    let anchor = button_anchor();
    let rect = stack.popups().first().ok_or("no popup")?.rect;
    let toggle = target_centre(&mut stack, &mut atlas, "scene.show_subframe")?;
    let flipped = stack.respond(&pressed(toggle.x, toggle.y), 0.0, &mut atlas);
    let segment = target_centre(&mut stack, &mut atlas, "scene.time_jump_unit.SECOND")?;
    let chosen = stack.respond(&pressed(segment.x, segment.y), 0.0, &mut atlas);
    let hanging_y = anchor.y + anchor.height - ANCHOR_OVERLAP_POINTS;

    assert!(
        (rect.y - hanging_y).abs() < 0.01 || rect.max_y() <= anchor.y + ANCHOR_OVERLAP_POINTS + 0.01,
        "below or above, the popover overlaps the button's edge by offset_overlap (region_popup.cc:268, :289)"
    );
    assert_eq!(flipped.choices.first().map(|choice| &choice.picked), Some(&PickedValue::Flag(true)));
    assert!(flipped.closed.is_empty() && !stack.is_empty());
    assert_eq!(chosen.choices.first().map(|choice| &choice.picked), Some(&PickedValue::Choice("SECOND".to_owned())));

    Ok(())
}

#[test]
fn a_dropdown_opens_a_child_list_whose_pick_answers_the_form() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let (form_id, _) = open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(playback_panel()), at(300.0, 200.0), PopupPlacement::BelowAnchor),
    )?;

    let dropdown = target_centre(&mut stack, &mut atlas, "scene.sync_mode")?;
    let opened = stack.respond(&pressed(dropdown.x, dropdown.y), 0.0, &mut atlas);
    let option_centre = target_centre(&mut stack, &mut atlas, "FRAME_DROP")?;
    let picked = stack.respond(&pressed(option_centre.x, option_centre.y), 0.0, &mut atlas);
    let form = stack.popups().first().ok_or("form closed")?;
    let PopupRegion::Form(region) = &form.region else { return Err("not a form".into()) };

    let current = region.rows().first().and_then(|row| match row {
        FormRow::Choice { current, .. } => Some(current.clone()),
        _ => None,
    });

    assert_eq!(opened.opened.len(), 1);

    let choice = picked.choices.first().ok_or("no choice")?;

    assert_eq!((choice.popup, choice.control_id.as_str()), (form_id, "scene.sync_mode"));
    assert_eq!(choice.picked, PickedValue::Choice("FRAME_DROP".to_owned()));
    assert_eq!(stack.popups().len(), 1);
    assert_eq!(current.as_deref(), Some("FRAME_DROP"));

    Ok(())
}

#[test]
fn a_number_steps_with_its_arrows_and_drags_then_reports_release() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(playback_panel()), at(300.0, 200.0), PopupPlacement::BelowAnchor),
    )?;

    let targets = stack.targets(&mut atlas);
    let (_, field) =
        targets.iter().find(|(_, target)| target.control_id == "scene.time_jump_delta").ok_or("no field")?;
    let field = field.rect;
    let middle_y = field.y + field.height * 0.5;
    let right = stack.respond(&pressed(field.max_x() - NUMBER_ARROW_POINTS * 0.5, middle_y), 0.0, &mut atlas);
    let start_x = field.x + field.width * 0.5;

    stack.respond(&pressed(start_x, middle_y), 0.0, &mut atlas);

    let dragged = stack.respond(&moved(start_x + 3.0 * NUMBER_DRAG_POINTS_PER_STEP, middle_y), 0.0, &mut atlas);
    let ended = stack.respond(&released(start_x + 3.0 * NUMBER_DRAG_POINTS_PER_STEP, middle_y), 0.0, &mut atlas);

    let stepped = match right.choices.first().map(|choice| &choice.picked) {
        Some(PickedValue::Number(number)) => *number,
        _ => f64::NAN,
    };
    let dragged_to = match dragged.choices.first().map(|choice| &choice.picked) {
        Some(PickedValue::Number(number)) => *number,
        _ => f64::NAN,
    };

    assert!((stepped - 1.1).abs() < 1e-9, "stepped to {stepped}");
    assert_eq!(right.choices.get(1).map(|choice| &choice.picked), Some(&PickedValue::Released));
    assert!((dragged_to - 1.4).abs() < 1e-9, "dragged to {dragged_to}");
    assert_eq!(ended.choices.first().map(|choice| &choice.picked), Some(&PickedValue::Released));

    Ok(())
}

#[test]
fn pressing_outside_a_form_closes_it_and_swallows_the_press() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(playback_panel()), at(300.0, 200.0), PopupPlacement::BelowAnchor),
    )?;

    let outside = stack.respond(&pressed(1300.0, 850.0), 0.0, &mut atlas);

    assert!(outside.consumed && outside.choices.is_empty() && stack.is_empty());

    Ok(())
}

#[test]
fn a_button_stays_disabled_while_its_choice_keeps_the_original() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let mut replace = button("replace", "Replace", true);

    replace.disabled_while =
        Some(ChoiceCondition { control_id: "replacement_action".to_owned(), identifier: "1".to_owned() });

    let form = FormSpec {
        title: Some("Replace Action".to_owned()),
        rows: vec![
            FormRow::Choice {
                key: "replacement_action".to_owned(),
                label: Some("Replacement Action".to_owned()),
                options: vec![option("1", "Walk"), option("2", "Run")],
                current: "1".to_owned(),
                segmented: false,
                enabled: true,
            },
            FormRow::Buttons { buttons: vec![button("cancel", "Cancel", false), replace] },
        ],
        width_points: None,
    };

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(form), at(500.0, 400.0), PopupPlacement::CentredOnAnchor),
    )?;

    let blocked = stack.respond(&key("return"), 0.0, &mut atlas);
    let dropdown = target_centre(&mut stack, &mut atlas, "replacement_action")?;

    stack.respond(&pressed(dropdown.x, dropdown.y), 0.0, &mut atlas);

    let run = target_centre(&mut stack, &mut atlas, "2")?;

    stack.respond(&pressed(run.x, run.y), 0.0, &mut atlas);

    let allowed = stack.respond(&key("return"), 0.0, &mut atlas);

    assert!(blocked.choices.is_empty() && blocked.closed.is_empty());
    assert_eq!(allowed.choices.first().map(|choice| choice.control_id.as_str()), Some("replace"));

    Ok(())
}

fn rename_form() -> FormSpec {
    FormSpec {
        title: Some("Rename".to_owned()),
        rows: vec![
            FormRow::TextField {
                key: "name".to_owned(),
                label: None,
                text: "Cube".to_owned(),
                placeholder: None,
                enabled: true,
                focused: true,
                submits: None,
            },
            FormRow::Buttons { buttons: vec![button("cancel", "Cancel", false), button("ok", "OK", true)] },
        ],
        width_points: None,
    }
}

#[test]
fn a_focused_text_field_replaces_its_selection_and_commits_on_return() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(rename_form()), at(500.0, 400.0), PopupPlacement::CentredOnAnchor),
    )?;

    stack.respond(&typed("Box"), 0.0, &mut atlas);
    stack.respond(&key("delete"), 0.0, &mut atlas);
    stack.respond(&typed("x!"), 0.0, &mut atlas);

    let committed = stack.respond(&key("return"), 0.0, &mut atlas);
    let confirmed = stack.respond(&key("return"), 0.0, &mut atlas);

    assert_eq!(committed.choices.first().map(|choice| &choice.picked), Some(&PickedValue::Text("Box!".to_owned())));
    assert!(committed.closed.is_empty());
    assert_eq!(confirmed.choices.first().map(|choice| choice.control_id.as_str()), Some("ok"));

    Ok(())
}

#[test]
fn pressing_inside_the_field_being_edited_keeps_editing_without_committing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(rename_form()), at(500.0, 400.0), PopupPlacement::CentredOnAnchor),
    )?;

    let field = target_centre(&mut stack, &mut atlas, "name")?;
    let pressed_inside = stack.respond(&pressed(field.x, field.y), 0.0, &mut atlas);

    stack.respond(&typed("Box"), 0.0, &mut atlas);

    let committed = stack.respond(&key("return"), 0.0, &mut atlas);

    assert!(pressed_inside.choices.is_empty() && pressed_inside.closed.is_empty());
    assert_eq!(committed.choices.first().map(|choice| &choice.picked), Some(&PickedValue::Text("Box".to_owned())));

    Ok(())
}

#[test]
fn escape_while_typing_cancels_the_edit_and_keeps_the_dialog() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(rename_form()), at(500.0, 400.0), PopupPlacement::CentredOnAnchor),
    )?;

    stack.respond(&typed("Gone"), 0.0, &mut atlas);

    let cancelled = stack.respond(&key("escape"), 0.0, &mut atlas);
    let closed = stack.respond(&key("escape"), 0.0, &mut atlas);

    assert!(cancelled.choices.is_empty() && cancelled.closed.is_empty() && cancelled.consumed);
    assert!(closed.closed.len() == 1 && stack.is_empty());

    Ok(())
}

#[test]
fn pressing_a_button_while_typing_commits_the_text_first() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(rename_form()), at(500.0, 400.0), PopupPlacement::CentredOnAnchor),
    )?;

    stack.respond(&typed("Sphere"), 0.0, &mut atlas);

    let ok = target_centre(&mut stack, &mut atlas, "ok")?;
    let pressed = stack.respond(&pressed(ok.x, ok.y), 0.0, &mut atlas);
    let picks: Vec<(&str, &PickedValue)> =
        pressed.choices.iter().map(|choice| (choice.control_id.as_str(), &choice.picked)).collect();

    assert_eq!(picks, vec![("name", &PickedValue::Text("Sphere".to_owned())), ("ok", &PickedValue::Pressed)]);
    assert!(stack.is_empty());

    Ok(())
}

#[test]
fn clicking_a_number_without_dragging_types_a_value() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(playback_panel()), at(300.0, 200.0), PopupPlacement::BelowAnchor),
    )?;

    let field = target_centre(&mut stack, &mut atlas, "scene.time_jump_delta")?;

    stack.respond(&pressed(field.x, field.y), 0.0, &mut atlas);
    stack.respond(&released(field.x, field.y), 0.0, &mut atlas);
    stack.respond(&typed("1.75"), 0.0, &mut atlas);

    let typed_reply = stack.respond(&key("return"), 0.0, &mut atlas);

    stack.respond(&pressed(field.x, field.y), 0.0, &mut atlas);
    stack.respond(&released(field.x, field.y), 0.0, &mut atlas);
    stack.respond(&typed("9"), 0.0, &mut atlas);

    let clamped = stack.respond(&key("return"), 0.0, &mut atlas);

    assert_eq!(typed_reply.choices.first().map(|choice| &choice.picked), Some(&PickedValue::Number(1.75)));
    assert_eq!(typed_reply.choices.get(1).map(|choice| &choice.picked), Some(&PickedValue::Released));
    assert_eq!(clamped.choices.first().map(|choice| &choice.picked), Some(&PickedValue::Number(2.0)));

    Ok(())
}

#[test]
fn a_submitting_field_presses_its_button_on_return_and_an_outside_press_keeps_the_typing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let mut submitting = rename_form();

    if let Some(FormRow::TextField { submits, .. }) = submitting.rows.first_mut() {
        *submits = Some("ok".to_owned());
    }

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(submitting), at(500.0, 400.0), PopupPlacement::CentredOnAnchor),
    )?;

    stack.respond(&typed("Cone"), 0.0, &mut atlas);

    let submitted = stack.respond(&key("return"), 0.0, &mut atlas);

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(rename_form()), at(500.0, 400.0), PopupPlacement::CentredOnAnchor),
    )?;
    stack.respond(&typed("Torus"), 0.0, &mut atlas);

    let outside = stack.respond(&pressed(1300.0, 850.0), 0.0, &mut atlas);

    let submitted_keys: Vec<&str> = submitted.choices.iter().map(|choice| choice.control_id.as_str()).collect();

    assert_eq!(submitted_keys, vec!["name", "ok"]);
    assert!(stack.is_empty());
    assert_eq!(outside.choices.first().map(|choice| &choice.picked), Some(&PickedValue::Text("Torus".to_owned())));

    Ok(())
}

#[test]
fn a_colour_row_opens_a_picker_whose_colour_answers_the_form() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let form = FormSpec {
        title: Some("Add Color Attribute".to_owned()),
        rows: vec![FormRow::Colour {
            key: "color".to_owned(),
            label: "Color".to_owned(),
            colour: [0.0, 0.0, 0.0, 1.0],
            has_alpha: true,
            enabled: true,
        }],
        width_points: None,
    };
    let (form_id, _) = open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(form), at(500.0, 300.0), PopupPlacement::CentredOnAnchor),
    )?;

    let swatch = target_centre(&mut stack, &mut atlas, "color")?;
    let opened = stack.respond(&pressed(swatch.x, swatch.y), 0.0, &mut atlas);
    let slider = target_centre(&mut stack, &mut atlas, "value")?;
    let lifted = stack.respond(&pressed(slider.x, slider.y - 70.0), 0.0, &mut atlas);
    let choice = lifted.choices.first().ok_or("no colour choice")?;

    assert_eq!(opened.opened.len(), 1);
    assert_eq!((choice.popup, choice.control_id.as_str()), (form_id, "color"));
    assert!(matches!(choice.picked, PickedValue::Colour(colour) if colour[0] > 0.5));

    Ok(())
}

#[test]
fn three_dialog_buttons_are_split_as_the_reference_splits_them() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let saving = FormSpec {
        title: None,
        rows: vec![
            FormRow::Text { text: "Untitled has unsaved changes.".to_owned(), secondary: false },
            FormRow::Buttons {
                buttons: vec![
                    button("discard", "Don't Save", false),
                    button("cancel", "Cancel", false),
                    button("save", "Save", true),
                ],
            },
        ],
        width_points: None,
    };

    open_in(
        &mut stack,
        &mut atlas,
        spec_of(PopupContent::Form(saving), at(100.0, 100.0), PopupPlacement::BelowAnchor),
    )?;

    let targets = stack.targets(&mut atlas);
    let rect_of = |control_id: &str| {
        targets.iter().find(|(_, target)| target.control_id == control_id).map(|(_, target)| target.rect)
    };
    let discard = rect_of("discard").ok_or("no Don't Save button")?;
    let cancel = rect_of("cancel").ok_or("no Cancel button")?;
    let save = rect_of("save").ok_or("no Save button")?;
    let row = discard.width + (save.max_x() - discard.max_x());

    assert!((discard.width / row - 0.3).abs() < 0.01, "Don't Save takes three tenths, took {}", discard.width / row);
    assert!((cancel.width - save.width).abs() < 0.5, "Cancel and Save share the rest");
    assert!(
        ((cancel.x - discard.max_x()) / row - 0.07).abs() < 0.01,
        "an empty column of seven hundredths sits between them"
    );
    assert!((save.x - cancel.max_x()).abs() < 0.5, "and none between Cancel and Save");

    Ok(())
}
