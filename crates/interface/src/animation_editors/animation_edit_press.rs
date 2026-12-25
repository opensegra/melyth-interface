use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_editor_paths::NO_ACTION;
use crate::animation_editors::editor_property::{ActionRangeField, AnimDataField, StripField};
use crate::animation_editors::melyth_animation_editors_edits::edit_action_plan;
use crate::animation_editors::melyth_animation_editors_edits::{
    AnimationCurveEdit, SMALLEST_STRIP_LENGTH_FRAMES, StripEdit, removed_from,
};
use crate::animation_editors::melyth_animation_editors_edits::{edited_curve, edited_modifiers};
use crate::animation_editors::melyth_animation_editors_engine::action_of_identifier;
use crate::animation_editors::melyth_animation_editors_engine::active_curve_reference;
use crate::animation_editors::melyth_animation_editors_engine::animation_editor_of;
use crate::animation_editors::melyth_animation_editors_engine::flag_of;
use crate::animation_editors::melyth_animation_editors_engine::named_of;
use crate::animation_editors::melyth_animation_editors_engine::number_of;
use crate::animation_editors::melyth_animation_editors_engine::text_of;
use crate::animation_editors::melyth_animation_editors_sidebar::action_range_of;
use melyth_action_values::animation_core_values::marker_operations::ActionOperation;
use melyth_action_values::rigging::animation_area::marker_target::MarkerTarget;
use melyth_action_values::rigging::drivers::action::SlotHandle;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::press_plan::PressPlan;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub fn change_active_curve_plan(
    engine: &EngineSnapshot,
    kind: AnimationEditorKind,
    area: &str,
    edit: &AnimationCurveEdit<'_>,
) -> Option<PressPlan> {
    let filter = engine.animation_area().filter(animation_editor_of(kind), area);
    let rows = engine.channel_rows(&filter);
    let reference = active_curve_reference(engine, &rows)?;
    let edited = edited_curve(engine.animated_curve(&reference)?, edit)?;

    Some(PressPlan::of_action(AnimationAction::ReplaceCurve { curve: reference, with: Box::new(edited) }))
}

pub fn change_active_strip_plan(engine: &EngineSnapshot, edit: &StripEdit<'_>) -> Option<PressPlan> {
    let (reference, strip) = engine.active_nla_strip()?;
    let mut edited = strip.clone();

    match edit {
        StripEdit::Field(field, shown) => match field {
            StripField::Name => edited.name = text_of(shown)?.to_owned(),
            StripField::Start => {
                edited.start = number_of(shown)?;
                edited.end = edited.start + strip.length();
            }
            StripField::End => edited.end = number_of(shown)?.max(strip.start + SMALLEST_STRIP_LENGTH_FRAMES),
            StripField::Extend => edited.extend = named_of(text_of(shown)?)?,
            StripField::Blend => edited.blend = named_of(text_of(shown)?)?,
            StripField::BlendIn => edited.blend_in = number_of(shown)?.max(0.0),
            StripField::BlendOut => edited.blend_out = number_of(shown)?.max(0.0),
            StripField::AutoBlend => edited.auto_blend = flag_of(shown)?,
            StripField::Reversed => edited.reversed = flag_of(shown)?,
            StripField::CyclicTime => edited.cyclic_time = flag_of(shown)?,
            StripField::Inertial => edited.inertial = flag_of(shown)?,
            StripField::Influence => edited.influence = number_of(shown)?.clamp(0.0, 1.0),
            StripField::AnimatedInfluence => edited.animated_influence = flag_of(shown)?,
            StripField::Repeat => edited.repeat = number_of(shown)?,
            StripField::Scale => edited.scale = number_of(shown)?,
            StripField::Muted => edited.muted = flag_of(shown)?,
            StripField::AnimatedTime => edited.animated_time = flag_of(shown)?,
            StripField::StripTime => edited.strip_time = Some(number_of(shown)?),
            StripField::Action => {
                edited.action = match text_of(shown)? {
                    NO_ACTION => None,
                    identifier => Some(action_of_identifier(identifier)?),
                }
            }
            StripField::Slot => edited.slot = Some(SlotHandle(text_of(shown)?.parse().ok()?)),
            StripField::ActionStart => edited.action_start = number_of(shown)?.min(strip.action_end),
            StripField::ActionEnd => edited.action_end = number_of(shown)?.max(strip.action_start),
            StripField::SyncLength => edited.sync_length = flag_of(shown)?,
        },
        StripEdit::UnassignSlot => edited.slot = None,
        StripEdit::Modifier(index, setting, shown) => {
            edited.modifiers = edited_modifiers(&strip.modifiers, *index, setting, shown)?;
        }
        StripEdit::RemoveModifier(index) => edited.modifiers = removed_from(&strip.modifiers, *index)?,
    }

    Some(PressPlan::of_action(AnimationAction::ReplaceStrip { strip: reference, with: Box::new(edited) }))
}

pub fn change_action_range_plan(
    engine: &EngineSnapshot,
    kind: AnimationEditorKind,
    field: ActionRangeField,
    shown: &ShownValue,
) -> Option<PressPlan> {
    let action_id = match kind {
        AnimationEditorKind::NonlinearAnimation => engine.active_nla_strip()?.1.action?,
        _ => engine.active_owner_animation()?.1?.action?,
    };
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
    let mode = engine.animation_area().filter(animation_editor_of(kind), area).mode;
    let mode_owner = (kind == AnimationEditorKind::DopeSheet)
        .then(|| MarkerTarget::action_owner(mode, engine.active_part_animation().as_ref()))
        .flatten()
        .map(|owner| owner.owner);
    let owner = match mode_owner {
        Some(owner) => owner,
        None => engine.active_owner_animation()?.0,
    };

    Some(edit_action_plan(ActionOperation::Assign { owner, action: Some(action) }))
}

pub fn change_anim_data_plan(engine: &EngineSnapshot, field: AnimDataField, shown: &ShownValue) -> Option<PressPlan> {
    let (owner, animation) = engine.active_owner_animation()?;
    let animation = animation.cloned().unwrap_or_default();
    let (mut blend, mut extend, mut influence) = (animation.blend, animation.extend, animation.influence);

    match field {
        AnimDataField::Blend => blend = named_of(text_of(shown)?)?,
        AnimDataField::Extend => extend = named_of(text_of(shown)?)?,
        AnimDataField::Influence => influence = number_of(shown)?.clamp(0.0, 1.0),
    }

    Some(edit_action_plan(ActionOperation::SetBlending { owner, blend, extend, influence }))
}

pub fn rename_slot_plan(engine: &EngineSnapshot, shown: &ShownValue) -> Option<PressPlan> {
    let (_, animation) = engine.active_owner_animation()?;
    let animation = animation?;
    let action = engine.action(animation.action?)?;
    let slot = animation
        .slot
        .and_then(|handle| action.slots.iter().find(|slot| slot.handle == handle))
        .or(action.slots.first())?;
    let operation =
        ActionOperation::RenameSlot { action: action.id, slot: slot.handle, name: text_of(shown)?.to_owned() };

    Some(edit_action_plan(operation))
}
