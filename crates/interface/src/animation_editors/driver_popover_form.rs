use melyth_action_values::animation_core_values::animation_channels::CurveRef;
use melyth_action_values::io::export::property::PathRoot;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::rigging::driver::drivers_fcurve::FCurve;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::press_plan::PressPlan;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::animation_editors::animation_editor_paths::{DRIVER_EXPRESSION, DRIVER_KIND, DRIVER_USE_SELF};
use crate::animation_editors::driver_facts::{driver_facts_of, target_settings};
use crate::animation_editors::editor_field_path::{DriverTargetSetting, FieldPath};
use crate::animation_editors::editor_property::EditorProperty;
use crate::animation_editors::melyth_animation_editors_edits::{AnimationCurveEdit, edited_curve};
use crate::animation_editors::melyth_animation_editors_sidebar::{sidebar_choices_of, title_of};
use crate::animation_editors::sidebar_facts::{DriverChoices, DriverFacts, DriverTargetFacts, DriverVariableFacts};
use crate::popup::form_rows::{FormButton, FormOption, FormRow, FormSpec};
use crate::popup::popup_reply::PickedValue;
use crate::region::live_property_reading::parse_engine_path;

pub const SHOW_DRIVERS_EDITOR_KEY: &str = OperatorId::SCREEN_DRIVERS_EDITOR_SHOW.idname();

const POPOVER_TITLE: &str = "Add/Edit Driver";
const POPOVER_WIDTH_POINTS: f32 = 320.0;
const ENABLED_KEY: &str = "driver_popover.enabled";
const ADD_VARIABLE_KEY: &str = "driver_popover.add_variable";
const REMOVE_VARIABLE_PREFIX: &str = "driver_popover.remove_variable.";
const SCRIPTED_KIND: &str = "scripted";
const FALLBACK_STEP: f64 = 0.1;
const FALLBACK_PRECISION: u8 = 3;
const SCENE_NAME: &str = "Scene";
const AXES: [&str; 4] = ["X", "Y", "Z", "W"];
const ROTATION_AXES: [&str; 4] = ["W", "X", "Y", "Z"];
const COLOUR_PARTS: [&str; 4] = ["R", "G", "B", "A"];

pub fn driven_property_title(path: &str) -> Option<String> {
    let parsed = parse_engine_path(path).ok()?;
    let property = parsed.property();
    let parts = match property {
        "rotation_quaternion" | "rotation_axis_angle" => ROTATION_AXES,
        named if named.contains("color") => COLOUR_PARTS,
        _ => AXES,
    };
    let element = parsed.index.and_then(|index| parts.get(index)).map(|part| format!("{part} ")).unwrap_or_default();
    let owner = match &parsed.root {
        PathRoot::DataBlock { name, .. } => name.as_str(),
        PathRoot::Scene => SCENE_NAME,
    };

    Some(format!("{owner} \u{2192} {element}{}", title_of(property)))
}

fn choice_row(key: String, label: &str, options: &[ChoiceOption], current: &str) -> FormRow {
    FormRow::Choice {
        key,
        label: Some(label.to_owned()),
        options: options
            .iter()
            .map(|option| FormOption {
                identifier: option.identifier.clone(),
                label: option.label.clone(),
                enabled: true,
            })
            .collect(),
        current: current.to_owned(),
        segmented: false,
        enabled: true,
    }
}

fn text_row(key: String, label: &str, text: &str) -> FormRow {
    FormRow::TextField {
        key,
        label: Some(label.to_owned()),
        text: text.to_owned(),
        placeholder: None,
        enabled: true,
        focused: false,
        submits: None,
    }
}

fn toggle_row(key: &str, label: &str, on: bool) -> FormRow {
    FormRow::Toggle { key: key.to_owned(), label: label.to_owned(), on, enabled: true, arrives: None }
}

fn number_row(key: String, label: &str, number: f32) -> FormRow {
    FormRow::Number {
        key,
        label: label.to_owned(),
        number: f64::from(number),
        step: FALLBACK_STEP,
        minimum: None,
        maximum: None,
        integer: false,
        precision: FALLBACK_PRECISION,
        enabled: true,
        arrives: None,
    }
}

fn button_row(key: String, label: &str, closes: bool) -> FormRow {
    let button =
        FormButton { key, label: label.to_owned(), enabled: true, default: false, closes, disabled_while: None };

    FormRow::Buttons { buttons: vec![button] }
}

fn target_rows(
    rows: &mut Vec<FormRow>,
    (variable, target): (usize, usize),
    kind: &str,
    facts: &DriverTargetFacts,
    choices: &DriverChoices,
) {
    for (setting, label) in target_settings(kind, facts) {
        let key = FieldPath::Target { variable, target, setting }.path();

        rows.push(match setting {
            DriverTargetSetting::BlockKind => choice_row(key, label, &facts.block_kinds, &facts.block_kind),
            DriverTargetSetting::Owner => choice_row(key, label, &facts.owners, &facts.owner),
            DriverTargetSetting::Bone => choice_row(key, label, &facts.bones, &facts.bone),
            DriverTargetSetting::Path => text_row(key, label, &facts.path),
            DriverTargetSetting::Channel => choice_row(key, label, &choices.transform_channels, &facts.channel),
            DriverTargetSetting::RotationMode => choice_row(key, label, &choices.rotation_modes, &facts.rotation_mode),
            DriverTargetSetting::Space => choice_row(key, label, &choices.transform_spaces, &facts.space),
            DriverTargetSetting::Context => choice_row(key, label, &choices.contexts, &facts.context),
            DriverTargetSetting::UseFallback => toggle_row(&key, label, facts.fallback.is_some()),
            DriverTargetSetting::Fallback => number_row(key, label, facts.fallback.unwrap_or_default()),
        });
    }
}

fn variable_rows(rows: &mut Vec<FormRow>, index: usize, variable: &DriverVariableFacts, choices: &DriverChoices) {
    rows.push(FormRow::Separator);
    rows.push(text_row(FieldPath::VariableName { index }.path(), "Name", &variable.name));
    rows.push(choice_row(FieldPath::VariableKind { index }.path(), "Type", &choices.variable_kinds, &variable.kind));

    for (target, facts) in variable.targets.iter().enumerate() {
        target_rows(rows, (index, target), &variable.kind, facts, choices);
    }

    if let Some(number) = &variable.shown_number {
        rows.push(FormRow::Text { text: format!("Value: {number}"), secondary: true });
    }

    rows.push(button_row(format!("{REMOVE_VARIABLE_PREFIX}{index}"), "Remove Variable", false));
}

fn driver_form(driven: &str, enabled: bool, driver: &DriverFacts, choices: &DriverChoices) -> FormSpec {
    let mut rows = vec![
        FormRow::Heading { text: "Driven Property:".to_owned() },
        FormRow::Text { text: driven.to_owned(), secondary: false },
        FormRow::Separator,
        toggle_row(ENABLED_KEY, "Driver:", enabled),
        choice_row(DRIVER_KIND.to_owned(), "Type", &choices.kinds, &driver.kind),
    ];

    if let Some(number) = &driver.shown_number {
        rows.push(FormRow::Text { text: format!("Driver Value: {number}"), secondary: false });
    }

    if driver.kind == SCRIPTED_KIND {
        rows.push(text_row(DRIVER_EXPRESSION.to_owned(), "Expression", &driver.expression));
        rows.push(toggle_row(DRIVER_USE_SELF, "Use Self", driver.use_self));
    }

    if let Some(issue) = &driver.issue {
        rows.push(FormRow::Text { text: issue.clone(), secondary: true });
    }

    rows.push(button_row(ADD_VARIABLE_KEY.to_owned(), "Add Input Variable", false));

    for (index, variable) in driver.variables.iter().enumerate() {
        variable_rows(&mut rows, index, variable, choices);
    }

    rows.push(FormRow::Separator);
    rows.push(button_row(SHOW_DRIVERS_EDITOR_KEY.to_owned(), "Show in Drivers Editor", true));

    FormSpec { title: Some(POPOVER_TITLE.to_owned()), rows, width_points: Some(POPOVER_WIDTH_POINTS) }
}

pub fn driver_popover_form(engine: &dyn SnapshotReads, path: &str, reference: &CurveRef) -> Option<FormSpec> {
    let curve = engine.animated_curve(reference)?;
    let driver = driver_facts_of(engine, curve.driver.as_ref()?, engine.driver_reading(reference));
    let choices = sidebar_choices_of(engine).driver;

    Some(driver_form(&driven_property_title(path)?, !curve.muted, &driver, &choices))
}

fn edited_driver_curve(curve: &FCurve, control_id: &str, picked: &PickedValue) -> Option<FCurve> {
    if control_id == ADD_VARIABLE_KEY {
        return edited_curve(curve, &AnimationCurveEdit::AddVariable);
    }

    if let Some(index) = control_id.strip_prefix(REMOVE_VARIABLE_PREFIX) {
        return edited_curve(curve, &AnimationCurveEdit::RemoveVariable(index.parse().ok()?));
    }

    let shown = match picked {
        PickedValue::Flag(on) => ShownValue::Flag(*on),
        PickedValue::Choice(identifier) => ShownValue::Choice(identifier.clone()),
        PickedValue::Text(text) => ShownValue::Text(text.clone()),
        PickedValue::Number(number) => ShownValue::Real(*number),
        _ => return None,
    };

    if control_id == ENABLED_KEY {
        return (shown != ShownValue::Flag(!curve.muted)).then(|| FCurve { muted: !curve.muted, ..curve.clone() });
    }

    if let Some(field) = FieldPath::of_path(control_id) {
        return edited_curve(curve, &AnimationCurveEdit::Field(&field, &shown));
    }

    edited_curve(curve, &AnimationCurveEdit::Property(EditorProperty::of_path(control_id)?, &shown))
}

pub fn driver_popover_plan(
    engine: &dyn SnapshotReads,
    reference: &CurveRef,
    control_id: &str,
    picked: &PickedValue,
) -> Option<PressPlan> {
    let curve = engine.animated_curve(reference)?;
    let edited = edited_driver_curve(curve, control_id, picked).filter(|edited| edited != curve)?;

    Some(PressPlan::of_action(AnimationAction::ReplaceCurve { curve: reference.clone(), with: Box::new(edited) }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys_of(form: &FormSpec) -> Vec<&str> {
        form.rows.iter().filter_map(FormRow::key).collect()
    }

    fn driver_of(kind: &str, variable_kind: &str) -> DriverFacts {
        DriverFacts {
            kind: kind.to_owned(),
            variables: vec![DriverVariableFacts {
                name: "var".to_owned(),
                kind: variable_kind.to_owned(),
                targets: vec![DriverTargetFacts::default()],
            }],
            ..DriverFacts::default()
        }
    }

    #[test]
    fn only_a_scripted_driver_has_an_expression() {
        let choices = DriverChoices::default();
        let scripted = driver_form("Cube", true, &driver_of(SCRIPTED_KIND, "single_property"), &choices);
        let summed = driver_form("Cube", true, &driver_of("sum", "single_property"), &choices);

        assert!(keys_of(&scripted).contains(&DRIVER_EXPRESSION));
        assert!(!keys_of(&summed).contains(&DRIVER_EXPRESSION));
    }

    #[test]
    fn a_variable_shows_only_the_settings_of_its_kind() {
        let choices = DriverChoices::default();
        let path = FieldPath::Target { variable: 0, target: 0, setting: DriverTargetSetting::Path }.path();
        let channel = FieldPath::Target { variable: 0, target: 0, setting: DriverTargetSetting::Channel }.path();
        let read = driver_form("Cube", true, &driver_of("sum", "single_property"), &choices);
        let moved = driver_form("Cube", true, &driver_of("sum", "transform_channel"), &choices);

        assert!(keys_of(&read).contains(&path.as_str()) && !keys_of(&read).contains(&channel.as_str()));
        assert!(keys_of(&moved).contains(&channel.as_str()) && !keys_of(&moved).contains(&path.as_str()));
    }

    #[test]
    fn the_driver_and_each_variable_show_their_number() {
        let mut driver = driver_of("sum", "single_property");

        driver.shown_number = Some("2.000".to_owned());
        driver.variables[0].shown_number = Some("1.571 (90.0\u{b0})".to_owned());

        let shown = driver_form("Cube", true, &driver, &DriverChoices::default());
        let texts: Vec<&str> = shown
            .rows
            .iter()
            .filter_map(|row| match row {
                FormRow::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();

        assert!(texts.contains(&"Driver Value: 2.000"));
        assert!(texts.contains(&"Value: 1.571 (90.0\u{b0})"));
    }

    #[test]
    fn the_title_names_the_owner_and_the_element() {
        assert_eq!(driven_property_title("objects[\"Cube\"].location[2]").as_deref(), Some("Cube \u{2192} Z Location"));
    }
}
