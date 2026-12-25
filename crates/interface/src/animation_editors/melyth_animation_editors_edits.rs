use crate::animation_editors::editor_field_path::{DriverTargetSetting, FieldPath, ModifierOwner, ModifierSetting};
use crate::animation_editors::editor_property::StripField;
use crate::animation_editors::editor_property::{CurveField, DriverField, EditorProperty, KeyField};
use crate::animation_editors::melyth_animation_editors_engine::flag_of;
use crate::animation_editors::melyth_animation_editors_engine::named_of;
use crate::animation_editors::melyth_animation_editors_engine::number_of;
use crate::animation_editors::melyth_animation_editors_engine::text_of;
use crate::animation_editors::melyth_animation_editors_sidebar::NO_OBJECT;
use melyth_action_values::document::keyframe::Easing;
use melyth_action_values::document::keyframe::Keyframe;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_action_values::rigging::driver::drivers_fcurve::FCurve;
use melyth_action_values::rigging::drivers::driver::DriverTarget;
use melyth_action_values::rigging::drivers::driver::DriverVariable;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::press_plan::PressPlan;
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use melyth_action_values::animation_core_values::marker_operations::ActionOperation;

pub const SMALLEST_STRIP_LENGTH_FRAMES: f32 = 0.001;

pub const VARIABLE_NAME_BASE: &str = "var";

pub const LARGEST_VARIABLE_NUMBER: u32 = 999;

pub fn removed_from<Listed: Clone>(listed: &[Listed], index: usize) -> Option<Vec<Listed>> {
    if index >= listed.len() {
        return None;
    }

    let mut kept = listed.to_vec();

    kept.remove(index);

    Some(kept)
}

pub fn next_variable_name(variables: &[DriverVariable]) -> String {
    let taken = |name: &str| variables.iter().any(|variable| variable.name == name);
    let numbered = (1..=LARGEST_VARIABLE_NUMBER).map(|number| format!("{VARIABLE_NAME_BASE}_{number:03}"));

    std::iter::once(VARIABLE_NAME_BASE.to_owned())
        .chain(numbered)
        .find(|name| !taken(name))
        .unwrap_or_else(|| VARIABLE_NAME_BASE.to_owned())
}

pub enum AnimationCurveEdit<'edit> {
    Property(EditorProperty, &'edit ShownValue),
    Field(&'edit FieldPath, &'edit ShownValue),
    RemoveModifier(usize),
    AddVariable,
    RemoveVariable(usize),
}

pub enum StripEdit<'edit> {
    Field(StripField, &'edit ShownValue),
    UnassignSlot,
    Modifier(usize, &'edit ModifierSetting, &'edit ShownValue),
    RemoveModifier(usize),
}

pub fn edited_key(key: &Keyframe, field: KeyField, shown: &ShownValue) -> Option<Keyframe> {
    let mut edited = *key;

    match field {
        KeyField::Interpolation => edited.interpolation = named_of(text_of(shown)?)?,
        KeyField::Easing => edited.easing = named_of::<Easing>(text_of(shown)?)?,
        KeyField::LeftHandle => edited.left_handle = named_of(text_of(shown)?)?,
        KeyField::RightHandle => edited.right_handle = named_of(text_of(shown)?)?,
        KeyField::Frame | KeyField::Value => {
            let axis = usize::from(field == KeyField::Value);
            let delta = number_of(shown)? - key.point[axis];

            edited.point[axis] += delta;
            edited.left[axis] += delta;
            edited.right[axis] += delta;
        }
        KeyField::LeftFrame | KeyField::LeftValue => {
            edited.left[usize::from(field == KeyField::LeftValue)] = number_of(shown)?;
            edited.left_handle = key.left_handle.freed();
        }
        KeyField::RightFrame | KeyField::RightValue => {
            edited.right[usize::from(field == KeyField::RightValue)] = number_of(shown)?;
            edited.right_handle = key.right_handle.freed();
        }
    }

    Some(edited)
}

pub fn edited_modifiers<Modifier>(
    modifiers: &[Modifier],
    index: usize,
    setting: &ModifierSetting,
    shown: &ShownValue,
) -> Option<Vec<Modifier>>
where
    Modifier: FieldReflect + Clone,
{
    let mut edited = modifiers.to_vec();
    let modifier = edited.get_mut(index)?;

    let applied = match setting {
        ModifierSetting::Muted => modifier.set_field("muted", &ShownValue::Flag(flag_of(shown)?)),
        ModifierSetting::Kind { field, element } => {
            let path = format!("kind.{field}");
            let current = modifier.field(&path);
            let changed = match (&current, element, shown) {
                (_, Some(element), _) => {
                    let element_path = format!("{path}.{element}");

                    return modifier
                        .set_field(&element_path, &ShownValue::Real(f64::from(number_of(shown)?)))
                        .then_some(edited);
                }
                (None | Some(ShownValue::Missing), None, ShownValue::Flag(true)) => ShownValue::Real(0.0),
                (None | Some(ShownValue::Missing), None, ShownValue::Flag(false)) => ShownValue::Missing,
                (_, None, ShownValue::Flag(flag)) => ShownValue::Flag(*flag),
                (_, None, ShownValue::Real(_) | ShownValue::Whole(_)) => ShownValue::Real(f64::from(number_of(shown)?)),
                (_, None, ShownValue::Choice(text) | ShownValue::Text(text)) => ShownValue::Choice(text.clone()),
                _ => return None,
            };

            modifier.set_field(&path, &changed)
        }
    };

    applied.then_some(edited)
}

pub fn edited_target(target: &DriverTarget, setting: DriverTargetSetting, shown: &ShownValue) -> Option<DriverTarget> {
    let mut edited = target.clone();
    let text = text_of(shown)?;

    match setting {
        DriverTargetSetting::Owner if text == NO_OBJECT => edited.owner = None,
        DriverTargetSetting::Owner => edited.owner = Some(AnimatedOwner::Object(PartId(text.parse().ok()?))),
        DriverTargetSetting::Path => edited.path = text.to_owned(),
        DriverTargetSetting::Channel => edited.channel = named_of(text)?,
        DriverTargetSetting::Space => edited.space = named_of(text)?,
    }

    Some(edited)
}

pub fn edited_curve(curve: &FCurve, edit: &AnimationCurveEdit<'_>) -> Option<FCurve> {
    let mut edited = curve.clone();

    match edit {
        AnimationCurveEdit::Property(EditorProperty::Curve(CurveField::Path), shown) => {
            edited.path = text_of(shown)?.to_owned()
        }
        AnimationCurveEdit::Property(EditorProperty::Curve(CurveField::Index), shown) => {
            edited.index = number_of(shown)?.max(0.0).round() as u32
        }
        AnimationCurveEdit::Property(EditorProperty::Curve(CurveField::ColourMode), shown) => {
            edited.colour_mode = named_of(text_of(shown)?)?
        }
        AnimationCurveEdit::Property(EditorProperty::Curve(CurveField::Smoothing), shown) => {
            edited.smoothing = named_of(text_of(shown)?)?
        }
        AnimationCurveEdit::Property(EditorProperty::Key(field), shown) => {
            let position = edited.keys.iter().position(|key| key.selected)?;
            edited.keys[position] = edited_key(&edited.keys[position], *field, shown)?;
        }
        AnimationCurveEdit::Property(EditorProperty::Driver(field), shown) => {
            let driver = edited.driver.as_mut()?;
            match field {
                DriverField::Kind => driver.kind = named_of(text_of(shown)?)?,
                DriverField::Expression => driver.expression = text_of(shown)?.to_owned(),
                DriverField::UseSelf => driver.use_self = flag_of(shown)?,
            }
        }
        AnimationCurveEdit::Field(FieldPath::Modifier { owner: ModifierOwner::Curve, index, setting }, shown) => {
            edited.modifiers = edited_modifiers(&curve.modifiers, *index, setting, shown)?;
        }
        AnimationCurveEdit::Field(FieldPath::VariableName { index }, shown) => {
            edited.driver.as_mut()?.variables.get_mut(*index)?.name = text_of(shown)?.to_owned();
        }
        AnimationCurveEdit::Field(FieldPath::VariableKind { index }, shown) => {
            let variable = edited.driver.as_mut()?.variables.get_mut(*index)?;

            variable.kind = named_of(text_of(shown)?)?;
            variable.targets.resize(variable.kind.target_count(), DriverTarget::default());
        }
        AnimationCurveEdit::Field(FieldPath::Target { variable, target, setting }, shown) => {
            let found = edited.driver.as_mut()?.variables.get_mut(*variable)?.targets.get_mut(*target)?;
            *found = edited_target(found, *setting, shown)?;
        }
        AnimationCurveEdit::RemoveModifier(index) => edited.modifiers = removed_from(&curve.modifiers, *index)?,
        AnimationCurveEdit::AddVariable => {
            let driver = edited.driver.as_mut()?;
            let name = next_variable_name(&driver.variables);

            driver.variables.push(DriverVariable::single_property(&name));
        }
        AnimationCurveEdit::RemoveVariable(index) => {
            let driver = edited.driver.as_mut()?;
            driver.variables = removed_from(&driver.variables, *index)?;
        }
        _ => return None,
    }

    Some(edited)
}

pub fn edit_action_plan(operation: ActionOperation) -> PressPlan {
    PressPlan::of_action(AnimationAction::EditAction { operation })
}
