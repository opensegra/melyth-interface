use crate::animation_editors::driver_facts::{BONE_PREFIX, NO_OBJECT};
use crate::animation_editors::editor_field_path::{DriverTargetSetting, FieldPath, ModifierOwner, ModifierSetting};
use crate::animation_editors::editor_property::StripField;
use crate::animation_editors::editor_property::{CurveField, DriverField, EditorProperty, KeyField};
use crate::animation_editors::melyth_animation_editors_engine::flag_of;
use crate::animation_editors::melyth_animation_editors_engine::named_of;
use crate::animation_editors::melyth_animation_editors_engine::number_of;
use crate::animation_editors::melyth_animation_editors_engine::text_of;
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::document::keyframe::Easing;
use melyth_action_values::document::keyframe::Keyframe;
use melyth_action_values::rigging::driver::drivers_fcurve::FCurve;
use melyth_action_values::rigging::drivers::driver::DriverTarget;
use melyth_action_values::rigging::drivers::driver::DriverVariable;
use melyth_action_values::rigging::drivers::driver::DriverVariableKind;
use melyth_action_values::rigging::drivers::driver_source::DriverSource;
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
    let shown_kind = target.shown_block_kind();

    match setting {
        DriverTargetSetting::BlockKind => {
            let kind: DataBlockKind = named_of(text_of(shown)?)?;

            if shown_kind != Some(kind) {
                edited.owner = None;
                edited.block_kind = stored_block_kind(kind);
            }
        }
        DriverTargetSetting::Owner => match text_of(shown)? {
            NO_OBJECT => {
                edited.owner = None;
                edited.block_kind = shown_kind.and_then(stored_block_kind);
            }
            chosen => {
                let key = DataBlockKey { kind: shown_kind?, id: chosen.parse().ok()? };

                edited.owner = Some(DriverSource::of_key(key));
                edited.block_kind = None;
            }
        },
        DriverTargetSetting::Bone => {
            edited.bone_target = match text_of(shown)? {
                NO_OBJECT => String::new(),
                chosen => chosen.strip_prefix(BONE_PREFIX)?.to_owned(),
            }
        }
        DriverTargetSetting::Path => edited.path = text_of(shown)?.to_owned(),
        DriverTargetSetting::Channel => edited.channel = named_of(text_of(shown)?)?,
        DriverTargetSetting::RotationMode => edited.rotation_mode = named_of(text_of(shown)?)?,
        DriverTargetSetting::Space => edited.space = named_of(text_of(shown)?)?,
        DriverTargetSetting::Context => edited.context = named_of(text_of(shown)?)?,
        DriverTargetSetting::UseFallback => {
            edited.fallback = flag_of(shown)?.then(|| target.fallback.unwrap_or_default());
        }
        DriverTargetSetting::Fallback => edited.fallback = Some(number_of(shown)?),
    }

    Some(edited)
}

fn stored_block_kind(kind: DataBlockKind) -> Option<DataBlockKind> {
    (kind != DataBlockKind::Object).then_some(kind)
}

fn reads_objects(kind: DriverVariableKind) -> bool {
    matches!(
        kind,
        DriverVariableKind::TransformChannel | DriverVariableKind::RotationDifference | DriverVariableKind::Distance
    )
}

fn change_variable_kind(variable: &mut DriverVariable, kind: DriverVariableKind) {
    variable.kind = kind;
    variable.targets.resize(kind.target_count(), DriverTarget::default());

    if !reads_objects(kind) {
        return;
    }

    for target in &mut variable.targets {
        target.block_kind = None;
        target.owner = target.owner.filter(|source| source.object().is_some());
    }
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

            change_variable_kind(variable, named_of(text_of(shown)?)?);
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

#[cfg(test)]
mod driver_target_tests {
    use super::*;
    use melyth_action_values::document::part::id::PartId;
    use melyth_action_values::rigging::animated_owner::AnimatedOwner;

    fn chosen(text: &str) -> ShownValue {
        ShownValue::Choice(text.to_owned())
    }

    fn edited(target: &DriverTarget, setting: DriverTargetSetting, shown: &ShownValue) -> DriverTarget {
        edited_target(target, setting, shown).unwrap_or_else(|| panic!("{setting:?} takes {shown:?}"))
    }

    #[test]
    fn a_new_kind_drops_the_data_block_and_the_next_choice_is_of_that_kind() {
        let cube = AnimatedOwner::Object(PartId(3));
        let target = DriverTarget { owner: Some(cube.into()), ..DriverTarget::default() };
        let kinded = edited(&target, DriverTargetSetting::BlockKind, &chosen("collection"));

        assert_eq!((kinded.owner, kinded.shown_block_kind()), (None, Some(DataBlockKind::Collection)));

        let picked = edited(&kinded, DriverTargetSetting::Owner, &chosen("8"));
        let key = DataBlockKey { kind: DataBlockKind::Collection, id: 8 };

        assert_eq!((picked.owner, picked.block_kind), (Some(DriverSource::Block(key)), None));

        let cleared = edited(&picked, DriverTargetSetting::Owner, &chosen(NO_OBJECT));

        assert_eq!((cleared.owner, cleared.shown_block_kind()), (None, Some(DataBlockKind::Collection)));
    }

    #[test]
    fn a_bone_named_none_is_not_the_empty_choice() {
        let named = edited(&DriverTarget::default(), DriverTargetSetting::Bone, &chosen("bone:none"));

        assert_eq!(named.bone_target, "none");
        assert_eq!(edited(&named, DriverTargetSetting::Bone, &chosen(NO_OBJECT)).bone_target, "");
    }

    #[test]
    fn a_transform_variable_keeps_only_objects() {
        let mut variable = DriverVariable::single_property("var");
        let key = DataBlockKey { kind: DataBlockKind::Material, id: 5 };

        variable.targets[0].owner = Some(DriverSource::of_key(key));
        change_variable_kind(&mut variable, DriverVariableKind::Distance);

        assert_eq!(variable.targets, [DriverTarget::default(), DriverTarget::default()]);
    }
}
