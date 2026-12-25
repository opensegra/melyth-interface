use crate::animation_editors::animation_command::ChannelToggle;
use crate::animation_editors::animation_snapshot::CurvePart;
use crate::animation_editors::editor_property::ToolFlag;
use crate::animation_editors::melyth_animation_editors_engine::channel_index_of;
use crate::animation_editors::melyth_animation_editors_engine::curves_of_row;
use melyth_actions::data::DataAction;
use melyth_actions::press_plan::PressPlan;
use melyth_action_values::animation_core_values::nla_operations::NlaOperation;
use melyth_actions::actions_animation::AnimationAction;
use melyth_foundation::preference_defaults::PreferenceDefaults;
use melyth_operators::animate_animation_core::animation_channels::channel_rows;
use melyth_operators::animate_animation_core::animation_channels::shown_rows_of;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_action_values::animation_core_values::animation_channels::ChannelFilter;
use melyth_action_values::animation_core_values::animation_channels::CurveRef;
use melyth_action_values::animation_core_values::channel_operations::ChannelOperation;
use melyth_action_values::animation_core_values::channel_operations::ChannelSetting;
use melyth_rigging_core::action_values_preferences_tools_requests::animation_display_preferences::only_selected_curve_keyframes;
use melyth_action_values::animation_core_values::key_operations::KeyPart;
use melyth_action_values::animation_core_values::key_operations::KeySelection;
use melyth_action_values::animation_core_values::key_operations::PickedKey;

pub const DRAG_AREA_SUFFIX: &str = ".drag";

pub const CURVE_CLICK_THRESHOLD_FRAMES: f32 = 0.001;

#[derive(Default)]
pub struct AnimationEditorsOutcome {
    pub applied: bool,
    pub changed_preferences: PreferenceDefaults,
}

impl AnimationEditorsOutcome {
    pub fn of_applied(applied: bool) -> Self {
        Self { applied, changed_preferences: PreferenceDefaults::default() }
    }

    pub fn with_preferences(changed_preferences: PreferenceDefaults) -> Self {
        Self { applied: true, changed_preferences }
    }
}

pub fn editable_curves(engine: &(impl EngineReads + ?Sized), filter: &ChannelFilter) -> Vec<CurveRef> {
    let only_selected = only_selected_curve_keyframes(&engine.view().animation_area.defaults);

    channel_rows(engine, filter)
        .into_iter()
        .filter(|row| !row.hidden && !row.locked && (!only_selected || row.selected))
        .filter_map(|row| row.kind.curve().cloned())
        .collect()
}

pub fn key_part_of(part: CurvePart) -> KeyPart {
    match part {
        CurvePart::Key => KeyPart::Key,
        CurvePart::LeftHandle => KeyPart::LeftHandle,
        CurvePart::RightHandle => KeyPart::RightHandle,
    }
}

pub fn channel_setting_of(toggle: ChannelToggle) -> ChannelSetting {
    match toggle {
        ChannelToggle::Mute => ChannelSetting::Mute,
        ChannelToggle::Protect => ChannelSetting::Protect,
        ChannelToggle::Hide => ChannelSetting::Hide,
        ChannelToggle::Expand => ChannelSetting::Expand,
        ChannelToggle::Solo => ChannelSetting::Solo,
    }
}

pub fn curves_between(
    engine: &(impl EngineReads + ?Sized),
    filter: &ChannelFilter,
    first: &str,
    last: &str,
) -> Vec<CurveRef> {
    let rows = channel_rows(engine, filter);
    let shown = shown_rows_of(&rows);
    let position_of = |key: &str| {
        channel_index_of(&rows, key).and_then(|row_index| shown.iter().position(|index| *index == row_index))
    };
    let (Some(first), Some(last)) = (position_of(first), position_of(last)) else { return Vec::new() };

    (first.min(last)..=first.max(last))
        .filter_map(|slot| shown.get(slot).copied())
        .flat_map(|index| curves_of_row(&rows, index))
        .collect()
}

pub fn picked_keys_of(
    engine: &(impl EngineReads + ?Sized),
    filter: &ChannelFilter,
    keys: &[(String, f32)],
) -> Vec<PickedKey> {
    let rows = channel_rows(engine, filter);

    keys.iter()
        .filter_map(|(channel, frame)| {
            let index = channel_index_of(&rows, channel)?;
            Some((curves_of_row(&rows, index), *frame))
        })
        .flat_map(|(curves, frame)| curves.into_iter().map(move |curve| PickedKey { curve, frame }))
        .collect()
}

pub fn edit_channels_plan(filter: &ChannelFilter, operation: ChannelOperation) -> PressPlan {
    PressPlan::of_action(AnimationAction::EditChannels { filter: filter.clone(), operation })
}

pub fn edit_nla_plan(filter: &ChannelFilter, operation: NlaOperation) -> PressPlan {
    PressPlan::of_action(AnimationAction::EditNla { filter: filter.clone(), operation })
}

pub fn select_keys_plan(filter: &ChannelFilter, selection: KeySelection) -> PressPlan {
    PressPlan::of_action(AnimationAction::SelectKeys { filter: filter.clone(), selection })
}

pub fn change_tool_flag_plan(engine: &EngineSnapshot, flag: ToolFlag, on: bool) -> PressPlan {
    let mut settings = engine.project().tool_settings().clone();
    let keyframing = &mut settings.keyframing;

    match flag {
        ToolFlag::SnapKeys => keyframing.snap_keys = on,
        ToolFlag::SnapDriverKeys => keyframing.snap_driver_keys = on,
        ToolFlag::ProportionalAction => keyframing.proportional_action = on,
        ToolFlag::ProportionalCurves => keyframing.proportional_curves = on,
    }

    PressPlan::of_action(DataAction::SetToolSettings { settings: Box::new(settings) })
}
