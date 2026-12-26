use melyth_action_values::animation_core_values::animation_channels::{AnimationChannelKind, ChannelFilter};
use melyth_action_values::animation_core_values::channel_operations::{
    ChannelOperation, ChannelSettingChange, ModifierType,
};
use melyth_action_values::animation_core_values::key_operations::{
    EditorKeyInsert, KeyOperation, KeyPart, KeySelection,
};
use melyth_action_values::animation_core_values::marker_operations::{ActionOperation, MarkerOperation};
use melyth_action_values::animation_core_values::nla_operations::{NlaOperation, StripRef};
use melyth_action_values::rigging::animation_area::animation_view_toggles::AnimationViewToggle;
use melyth_action_values::rigging::animation_area::editor_drag_step::EditorDragStep;
use melyth_action_values::rigging::animation_area::marker_target::MarkerTarget;
use melyth_action_values::rigging::drivers::action::ActionId;
use melyth_action_values::rigging::part_selection::SelectAllAction;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::press_plan::PressPlan;
use melyth_engine_session::animation_area_engine_requests::AnimationAreaEngineRequest;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::animation_editors::animation_command::{AnimationEditorCommand, DragTarget, StripPick};
use crate::animation_editors::animation_edit_press::{change_active_curve_plan, change_active_strip_plan};
use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::editor_field_path::{FieldPath, ModifierOwner};
use crate::animation_editors::melyth_animation_editors_commands::{
    CURVE_CLICK_THRESHOLD_FRAMES, DRAG_AREA_SUFFIX, channel_setting_of, curves_between, edit_channels_plan,
    edit_nla_plan, editable_curves, key_part_of, picked_keys_of, select_keys_plan,
};
use crate::animation_editors::melyth_animation_editors_edits::{AnimationCurveEdit, StripEdit};
use crate::animation_editors::melyth_animation_editors_engine::{
    animation_editor_of, channel_index_of, channel_kind_of_key, curves_of_row, marker_target_of, named_of, text_of,
};

pub enum AnimationPress {
    Plan(PressPlan),
    AreaRequest(AnimationAreaEngineRequest),
}

fn strip_reference_of(engine: &dyn SnapshotReads, filter: &ChannelFilter, pick: &StripPick) -> Option<StripRef> {
    let Some(AnimationChannelKind::NlaTrack { owner, track }) = channel_kind_of_key(engine, filter, &pick.channel)
    else {
        return None;
    };

    Some(StripRef { owner, track, strip: pick.strip })
}

fn drag_step_of(
    engine: &dyn SnapshotReads,
    kind: AnimationEditorKind,
    area: &str,
    filter: ChannelFilter,
    target: DragTarget,
) -> EditorDragStep {
    let keyframing = &engine.tool_settings().keyframing;
    let snaps = if kind == AnimationEditorKind::Drivers { keyframing.snap_driver_keys } else { keyframing.snap_keys };
    let merge = engine.animation_area().is_on(AnimationViewToggle::AutoMergeKeys, area);
    let syncs =
        kind == AnimationEditorKind::DopeSheet && engine.animation_area().is_on(AnimationViewToggle::MarkerSync, area);

    match target {
        DragTarget::Strips => EditorDragStep::StripMove { filter, snaps },
        DragTarget::Markers => EditorDragStep::MarkerMove { target: marker_target_of(engine, kind, area) },
        DragTarget::Keys => EditorDragStep::KeyMove {
            filter,
            moves_values: kind.moves_key_values(),
            merge,
            snaps,
            syncs_markers: syncs.then_some(MarkerTarget::Scene),
        },
    }
}

fn select_markers_plan(
    engine: &dyn SnapshotReads,
    kind: AnimationEditorKind,
    area: &str,
    operation: MarkerOperation,
) -> PressPlan {
    let pose_markers_of = marker_target_of(engine, kind, area).pose_markers_of();

    PressPlan::of_action(AnimationAction::EditMarkers { operation, pose_markers_of: pose_markers_of.map(ActionId) })
}

fn list_command_plan(
    engine: &dyn SnapshotReads,
    kind: AnimationEditorKind,
    area: &str,
    filter: &ChannelFilter,
    command: &AnimationEditorCommand,
) -> Option<PressPlan> {
    use AnimationEditorCommand as Command;

    let plan = match command {
        Command::ClickChannel { channel, extend, extend_range, children_only } => {
            let operation = ChannelOperation::Click {
                channel: channel_kind_of_key(engine, filter, channel)?,
                extend: *extend,
                children_only: *children_only,
                extend_range: *extend_range,
            };

            edit_channels_plan(filter, operation)
        }
        Command::BoxSelectChannels { channels, extend, deselect } => {
            let channels = channels.iter().filter_map(|key| channel_kind_of_key(engine, filter, key)).collect();

            edit_channels_plan(filter, ChannelOperation::Box { channels, extend: *extend, deselect: *deselect })
        }
        Command::SelectChannelKeys { channel, extend } => {
            let channel = channel_kind_of_key(engine, filter, channel)?;

            edit_channels_plan(filter, ChannelOperation::SelectKeys { channel, extend: *extend })
        }
        Command::FlipChannelSetting { channel, setting } => {
            let channel = channel_kind_of_key(engine, filter, channel)?;
            let operation = ChannelOperation::Setting {
                setting: channel_setting_of(*setting),
                change: ChannelSettingChange::Toggle,
                channel: Some(channel),
            };

            edit_channels_plan(filter, operation)
        }
        Command::PushDown { channel } => {
            let owner = channel_kind_of_key(engine, filter, channel)?.owner()?;

            PressPlan::of_action(AnimationAction::EditAction { operation: ActionOperation::PushDown { owner } })
        }
        Command::SelectMarker { frame, extend, camera } => select_markers_plan(
            engine,
            kind,
            area,
            MarkerOperation::Select { frame: *frame, extend: *extend, camera: *camera },
        ),
        Command::SelectSideMarkers { before, extend } => {
            select_markers_plan(engine, kind, area, MarkerOperation::SelectSide { left: *before, extend: *extend })
        }
        Command::BoxSelectMarkers { frames, extend, deselect } => {
            let operation = MarkerOperation::SelectBox { frames: *frames, extend: *extend, deselect: *deselect };

            select_markers_plan(engine, kind, area, operation)
        }
        Command::UnassignStripSlot => change_active_strip_plan(engine, &StripEdit::UnassignSlot)?,
        Command::RemoveModifier { owner: ModifierOwner::Curve, index } => {
            change_active_curve_plan(engine, kind, area, &AnimationCurveEdit::RemoveModifier(*index))?
        }
        Command::RemoveModifier { owner: ModifierOwner::Strip, index } => {
            change_active_strip_plan(engine, &StripEdit::RemoveModifier(*index))?
        }
        Command::CopyModifiers { owner: ModifierOwner::Curve } => {
            edit_channels_plan(filter, ChannelOperation::CopyModifiers)
        }
        Command::CopyModifiers { owner: ModifierOwner::Strip } => edit_nla_plan(filter, NlaOperation::CopyModifiers),
        Command::PasteModifiers { owner: ModifierOwner::Curve } => {
            edit_channels_plan(filter, ChannelOperation::PasteModifiers { only_active: true, replace: false })
        }
        Command::PasteModifiers { owner: ModifierOwner::Strip } => {
            edit_nla_plan(filter, NlaOperation::PasteModifiers { replace: false })
        }
        Command::AddDriverVariable => change_active_curve_plan(engine, kind, area, &AnimationCurveEdit::AddVariable)?,
        Command::RemoveDriverVariable { index } => {
            change_active_curve_plan(engine, kind, area, &AnimationCurveEdit::RemoveVariable(*index))?
        }
        _ => return None,
    };

    Some(plan)
}

fn canvas_command_press(
    engine: &dyn SnapshotReads,
    kind: AnimationEditorKind,
    area: &str,
    filter: ChannelFilter,
    command: AnimationEditorCommand,
) -> AnimationPress {
    use AnimationEditorCommand as Command;

    let drag_area = format!("{area}{DRAG_AREA_SUFFIX}");
    let plan = match command {
        Command::ClickKeys { channel, frame, threshold_frames, extend, column } => {
            let curves = if column {
                Vec::new()
            } else {
                let rows = engine.channel_rows(&filter);
                let Some(index) = channel_index_of(&rows, &channel) else {
                    return AnimationPress::Plan(PressPlan::default());
                };

                curves_of_row(&rows, index)
            };
            let selection = KeySelection::Click { curves, frame, threshold_frames, extend, column, part: KeyPart::Key };

            select_keys_plan(&filter, selection)
        }
        Command::SelectSideKeys { before, extend } if kind == AnimationEditorKind::NonlinearAnimation => {
            edit_nla_plan(&filter, NlaOperation::Side { before, extend })
        }
        Command::SelectSideKeys { before, extend } => select_keys_plan(&filter, KeySelection::Side { before, extend }),
        Command::ClickInsertKey { frame, channel_value, extend } => {
            let channels = if extend { EditorKeyInsert::SelectedAtCursor } else { EditorKeyInsert::ActiveAtCursor };
            let operation = KeyOperation::Insert { channels };

            PressPlan::of_action(AnimationAction::EditKeys { filter, operation, cursor: Some([frame, channel_value]) })
        }
        Command::SetGraphCursor { frame, cursor_value } => {
            PressPlan::of_action(AnimationAction::SetGraphCursor { area: Some(area.to_owned()), frame, cursor_value })
        }
        Command::ClickCurvePoint { curve, frame, part, extend, column } => {
            let Some(AnimationChannelKind::Curve { curve }) = channel_kind_of_key(engine, &filter, &curve) else {
                return AnimationPress::Plan(PressPlan::default());
            };

            let selection = KeySelection::Click {
                curves: vec![curve],
                frame,
                threshold_frames: CURVE_CLICK_THRESHOLD_FRAMES,
                extend,
                column,
                part: key_part_of(part),
            };

            select_keys_plan(&filter, selection)
        }
        Command::ClickWholeCurve { curve, extend } => {
            let Some(AnimationChannelKind::Curve { curve }) = channel_kind_of_key(engine, &filter, &curve) else {
                return AnimationPress::Plan(PressPlan::default());
            };

            select_keys_plan(&filter, KeySelection::WholeCurve { curve, extend })
        }
        Command::DeselectAllKeys => select_keys_plan(&filter, KeySelection::All { action: SelectAllAction::Deselect }),
        Command::BoxSelectKeys { first_channel, last_channel, frames, extend, deselect } => {
            let curves = curves_between(engine, &filter, &first_channel, &last_channel);

            select_keys_plan(&filter, KeySelection::Box { curves, frames, values: None, extend, deselect })
        }
        Command::BoxSelectCurvePoints { frames, values, extend, deselect } => {
            let curves = editable_curves(engine, &filter);

            select_keys_plan(&filter, KeySelection::Box { curves, frames, values: Some(values), extend, deselect })
        }
        Command::PickKeys { keys, extend, deselect } => {
            let picked: Vec<(String, f32)> = keys.into_iter().map(|pick| (pick.channel, pick.frame)).collect();
            let keys = picked_keys_of(engine, &filter, &picked);

            select_keys_plan(&filter, KeySelection::Keys { keys, extend, deselect })
        }
        Command::DuplicateStrips { linked } => edit_nla_plan(&filter, NlaOperation::Duplicate { linked }),
        Command::ClickStrip { strip, extend } => {
            let strip = strip.as_ref().and_then(|pick| strip_reference_of(engine, &filter, pick));

            edit_nla_plan(&filter, NlaOperation::Click { strip, extend })
        }
        Command::BoxSelectStrips { strips, extend, deselect } => {
            let strips: Vec<StripRef> =
                strips.iter().filter_map(|pick| strip_reference_of(engine, &filter, pick)).collect();

            edit_nla_plan(&filter, NlaOperation::Box { strips, extend, deselect })
        }
        Command::StartDrag { target } => {
            let is_live = engine.animation_area().is_on(AnimationViewToggle::RealtimeUpdate, area);
            let step = drag_step_of(engine, kind, area, filter, target);

            return AnimationPress::AreaRequest(AnimationAreaEngineRequest::EditorDragStart {
                area: drag_area,
                is_live,
                step,
                control_held: false,
            });
        }
        Command::UpdateDrag { frames, values, precise } => {
            return AnimationPress::AreaRequest(AnimationAreaEngineRequest::EditorDragUpdate {
                area: drag_area,
                frames: f64::from(frames),
                values: f64::from(values),
                control_held: precise,
            });
        }
        Command::FinishDrag { cancelled } => {
            return AnimationPress::AreaRequest(AnimationAreaEngineRequest::EditorDragFinish {
                area: drag_area,
                cancelled,
            });
        }
        Command::ApplyKeySlider | Command::CancelKeySlider => {
            let keeping = command == Command::ApplyKeySlider;

            return AnimationPress::AreaRequest(AnimationAreaEngineRequest::KeySliderFinish {
                area: area.to_owned(),
                keeping,
            });
        }
        _ => PressPlan::default(),
    };

    AnimationPress::Plan(plan)
}

pub fn animation_command_press(
    engine: &dyn SnapshotReads,
    kind: AnimationEditorKind,
    area: &str,
    command: AnimationEditorCommand,
) -> AnimationPress {
    let filter = engine.animation_area().filter(animation_editor_of(kind), area);

    animation_command_press_in(engine, (kind, filter), area, command)
}

pub fn animation_command_press_in(
    engine: &dyn SnapshotReads,
    (kind, filter): (AnimationEditorKind, ChannelFilter),
    area: &str,
    command: AnimationEditorCommand,
) -> AnimationPress {
    if let Some(plan) = list_command_plan(engine, kind, area, &filter, &command) {
        return AnimationPress::Plan(plan);
    }

    canvas_command_press(engine, kind, area, filter, command)
}

pub fn add_modifier_plan(
    engine: &dyn SnapshotReads,
    kind: AnimationEditorKind,
    area: &str,
    owner: ModifierOwner,
    shown: &ShownValue,
) -> Option<PressPlan> {
    let modifier = text_of(shown)?;
    if modifier.is_empty() {
        return None;
    }

    let filter = engine.animation_area().filter(animation_editor_of(kind), area);
    let modifier: ModifierType = named_of(modifier)?;
    let plan = match owner {
        ModifierOwner::Curve => {
            edit_channels_plan(&filter, ChannelOperation::AddModifier { modifier, only_active: true })
        }
        ModifierOwner::Strip => edit_nla_plan(&filter, NlaOperation::AddModifier { modifier }),
    };

    Some(plan)
}

pub fn field_path_plan(
    engine: &dyn SnapshotReads,
    kind: AnimationEditorKind,
    area: &str,
    field: &FieldPath,
    shown: &ShownValue,
) -> Option<PressPlan> {
    match field {
        FieldPath::ChannelName { channel } => {
            let filter = engine.animation_area().filter(animation_editor_of(kind), area);
            let channel = channel_kind_of_key(engine, &filter, channel)?;
            let operation = ChannelOperation::Rename { channel, name: text_of(shown)?.to_owned() };

            Some(edit_channels_plan(&filter, operation))
        }
        FieldPath::Modifier { owner: ModifierOwner::Strip, index, setting } => {
            change_active_strip_plan(engine, &StripEdit::Modifier(*index, setting, shown))
        }
        _ => change_active_curve_plan(engine, kind, area, &AnimationCurveEdit::Field(field, shown)),
    }
}
