use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::editor_property::{ActionRangeField, AnimDataField, StripField};
use crate::animation_editors::melyth_animation_editors_edits::edit_action_plan;
use crate::animation_editors::melyth_animation_editors_edits::{
    AnimationCurveEdit, SMALLEST_STRIP_LENGTH_FRAMES, StripEdit, removed_from,
};
use crate::animation_editors::melyth_animation_editors_edits::{edited_curve, edited_modifiers};
use crate::animation_editors::melyth_animation_editors_engine::action_of_identifier;
use crate::animation_editors::melyth_animation_editors_engine::active_curve_reference;
use crate::animation_editors::melyth_animation_editors_engine::active_owner_animation;
use crate::animation_editors::melyth_animation_editors_engine::active_part_animation;
use crate::animation_editors::melyth_animation_editors_engine::active_strip;
use crate::animation_editors::melyth_animation_editors_engine::animation_editor_of;
use crate::animation_editors::melyth_animation_editors_engine::flag_of;
use crate::animation_editors::melyth_animation_editors_engine::named_of;
use crate::animation_editors::melyth_animation_editors_engine::number_of;
use crate::animation_editors::melyth_animation_editors_engine::text_of;
use crate::animation_editors::melyth_animation_editors_sidebar::action_range_of;
use melyth_actions::press_plan::PressPlan;
use melyth_actions::actions_animation::AnimationAction;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_operators::animate_animation_core::animation_channels::{channel_rows, listed_curve};
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_action_values::rigging::animation_area::marker_target::MarkerTarget;
use melyth_action_values::animation_core_values::marker_operations::ActionOperation;

pub fn change_active_curve_plan(
    engine: &EngineSnapshot,
    kind: AnimationEditorKind,
    area: &str,
    edit: &AnimationCurveEdit<'_>,
) -> Option<PressPlan> {
    let filter = engine.view().animation_area.filter(animation_editor_of(kind), area);
    let rows = channel_rows(engine, &filter);
    let reference = active_curve_reference(engine, &rows)?;
    let edited = edited_curve(listed_curve(engine.project(), &reference)?, edit)?;

    Some(PressPlan::of_action(AnimationAction::ReplaceCurve { curve: reference, with: Box::new(edited) }))
}

pub fn change_active_strip_plan(engine: &EngineSnapshot, edit: &StripEdit<'_>) -> Option<PressPlan> {
    let (reference, strip) = active_strip(engine)?;
    let mut edited = strip.clone();

    match edit {
        StripEdit::Field(field, shown) => match field {
            StripField::Name => edited.name = text_of(shown)?.to_owned(),
            StripField::Start => edited.start = number_of(shown)?.min(strip.end - SMALLEST_STRIP_LENGTH_FRAMES),
            StripField::End => edited.end = number_of(shown)?.max(strip.start + SMALLEST_STRIP_LENGTH_FRAMES),
            StripField::Extend => edited.extend = named_of(text_of(shown)?)?,
            StripField::Blend => edited.blend = named_of(text_of(shown)?)?,
            StripField::BlendIn => edited.blend_in = number_of(shown)?,
            StripField::BlendOut => edited.blend_out = number_of(shown)?,
            StripField::AutoBlend => edited.auto_blend = flag_of(shown)?,
            StripField::Reversed => edited.reversed = flag_of(shown)?,
            StripField::CyclicTime => edited.cyclic_time = flag_of(shown)?,
            StripField::Inertial => edited.inertial = flag_of(shown)?,
            StripField::Influence => edited.influence = number_of(shown)?,
            StripField::AnimatedInfluence => edited.animated_influence = flag_of(shown)?,
            StripField::Repeat => edited.repeat = number_of(shown)?,
            StripField::Scale => edited.scale = number_of(shown)?,
        },
        StripEdit::Modifier(index, setting, shown) => {
            edited.modifiers = edited_modifiers(&strip.modifiers, *index, setting, shown)?;
        }
        StripEdit::RemoveModifier(index) => edited.modifiers = removed_from(&strip.modifiers, *index)?,
    }

    Some(PressPlan::of_action(AnimationAction::ReplaceStrip { strip: reference, with: Box::new(edited) }))
}

pub fn change_action_range_plan(
    engine: &EngineSnapshot,
    field: ActionRangeField,
    shown: &ShownValue,
) -> Option<PressPlan> {
    let (_, animation) = active_owner_animation(engine)?;
    let action_id = animation?.action?;
    let range = action_range_of(engine, action_id)?;

    let (manual, start, end, cyclic) = match field {
        ActionRangeField::Manual => (flag_of(shown)?, range.start, range.end, range.cyclic),
        ActionRangeField::Start => (true, number_of(shown)?, range.end, range.cyclic),
        ActionRangeField::End => (true, range.start, number_of(shown)?, range.cyclic),
        ActionRangeField::Cyclic => (range.manual, range.start, range.end, flag_of(shown)?),
    };
    let frames = manual.then_some([start, end]);
    let operation = ActionOperation::SetFrameRange { action: action_id, range: frames, cyclic };

    Some(edit_action_plan(operation))
}

pub fn assign_action_plan(
    engine: &EngineSnapshot,
    kind: AnimationEditorKind,
    area: &str,
    shown: &ShownValue,
) -> Option<PressPlan> {
    let action = action_of_identifier(text_of(shown)?)?;
    let mode = engine.view().animation_area.filter(animation_editor_of(kind), area).mode;
    let mode_owner = (kind == AnimationEditorKind::DopeSheet)
        .then(|| MarkerTarget::action_owner(mode, active_part_animation(engine).as_ref()))
        .flatten()
        .map(|owner| owner.owner);
    let owner = match mode_owner {
        Some(owner) => owner,
        None => active_owner_animation(engine)?.0,
    };

    Some(edit_action_plan(ActionOperation::Assign { owner, action: Some(action) }))
}

pub fn change_anim_data_plan(engine: &EngineSnapshot, field: AnimDataField, shown: &ShownValue) -> Option<PressPlan> {
    let (owner, animation) = active_owner_animation(engine)?;
    let animation = animation.unwrap_or_default();
    let (mut blend, mut extend, mut influence) = (animation.blend, animation.extend, animation.influence);

    match field {
        AnimDataField::Blend => blend = named_of(text_of(shown)?)?,
        AnimDataField::Extend => extend = named_of(text_of(shown)?)?,
        AnimDataField::Influence => influence = number_of(shown)?.clamp(0.0, 1.0),
    }

    Some(edit_action_plan(ActionOperation::SetBlending { owner, blend, extend, influence }))
}

pub fn rename_slot_plan(engine: &EngineSnapshot, shown: &ShownValue) -> Option<PressPlan> {
    let (_, animation) = active_owner_animation(engine)?;
    let animation = animation?;
    let action = engine.project().action(animation.action?)?;
    let slot = animation
        .slot
        .and_then(|handle| action.slots.iter().find(|slot| slot.handle == handle))
        .or(action.slots.first())?;
    let operation =
        ActionOperation::RenameSlot { action: action.id, slot: slot.handle, name: text_of(shown)?.to_owned() };

    Some(edit_action_plan(operation))
}
