use crate::ffi_editor_snapshots::melyth_animation_editors_edits::{
    assign_action, change_action_range, change_active_curve, change_active_strip, change_anim_data, change_shape_key,
    rename_slot,
};
use crate::ffi_editor_snapshots::melyth_animation_editors_engine::answer_area_request;
use crate::ffi_host::melyth_engine::MelythEngine;
use crate::interface_region_content::property_apply::apply_property;
use melyth_actions::press_plan::PressPlan;
use melyth_interface::animation_editors::animation_command_press::{
    AnimationPress, add_modifier_plan, animation_command_press, animation_command_press_in, field_path_plan,
};
use melyth_interface::animation_editors::animation_editor_paths::FRAME_CURRENT_PATH;
use melyth_interface::animation_editors::timeline_mode_keys::timeline_mode_filter;
use melyth_interface::timeline::melyth_timeline_snapshot::shows_keys_from_selected_only;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::preference_defaults::PreferenceDefaults;
use melyth_interface::animation_editors::animation_command::{AnimationEditorCommand, ChannelToggle};
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::editor_field_path::FieldPath;
use melyth_interface::animation_editors::editor_property::{AreaSetting, EditorProperty, ToolFlag};
use melyth_interface::animation_editors::melyth_animation_editors_commands::AnimationEditorsOutcome;
use melyth_interface::animation_editors::melyth_animation_editors_commands::change_tool_flag_plan;

use melyth_interface::animation_editors::melyth_animation_editors_edits::AnimationCurveEdit;
use melyth_interface::animation_editors::melyth_animation_editors_edits::StripEdit;
use melyth_interface::animation_editors::melyth_animation_editors_engine::animation_editor_of;

use melyth_interface::animation_editors::melyth_animation_editors_engine::channel_kind_of_key;

use melyth_interface::animation_editors::melyth_animation_editors_engine::flag_of;

use melyth_interface::animation_editors::melyth_animation_editors_engine::named_of;
use melyth_interface::animation_editors::melyth_animation_editors_engine::number_of;
use melyth_interface::animation_editors::melyth_animation_editors_engine::text_of;

use melyth_action_values::animation_core_values::animation_channels::AnimationChannelKind;
use melyth_action_values::rigging::animation_area::animation_area_settings::AnimationAreaSettings;
use melyth_action_values::rigging::animation_area::animation_editor::AnimationEditor;
use melyth_engine_session::animation_area_engine_requests::{AnimationAreaEngineReply, AnimationAreaEngineRequest};

use melyth_action_values::rigging::animation_area::animation_area_settings::{cursor_value_key, shows_cursor_key};

pub fn apply_animation_editors_typed(
    melyth: &mut MelythEngine,
    kind: AnimationEditorKind,
    area: &str,
    command: AnimationEditorCommand,
) -> AnimationEditorsOutcome {
    let filter = melyth.engine.published_snapshot().animation_area().filter(animation_editor_of(kind), area);

    if let AnimationEditorCommand::FlipChannelSetting { channel, setting } = &command
        && *setting == ChannelToggle::Expand
        && channel_kind_of_key(&*melyth.engine.published_snapshot(), &filter, channel)
            == Some(AnimationChannelKind::Summary)
    {
        return AnimationEditorsOutcome::with_preferences(flipped_summary_collapse(melyth, kind, area));
    }

    let press = animation_command_press(&*melyth.engine.published_snapshot(), kind, area, command);

    AnimationEditorsOutcome::of_applied(perform_animation_press(melyth, press))
}

pub fn apply_timeline_mode_keys(
    melyth: &mut MelythEngine,
    area: &str,
    command: AnimationEditorCommand,
) -> AnimationEditorsOutcome {
    let snapshot = melyth.engine.published_snapshot();
    let filter = timeline_mode_filter(shows_keys_from_selected_only(&*snapshot));
    let press = animation_command_press_in(&*snapshot, (AnimationEditorKind::DopeSheet, filter), area, command);

    AnimationEditorsOutcome::of_applied(perform_animation_press(melyth, press))
}

fn perform_animation_press(melyth: &mut MelythEngine, press: AnimationPress) -> bool {
    match press {
        AnimationPress::Plan(plan) => melyth.engine.perform_press_plan(plan),
        AnimationPress::AreaRequest(request) => answer_area_request(melyth, request),
    }
}

fn perform_plan(melyth: &mut MelythEngine, plan: Option<PressPlan>) -> Option<bool> {
    Some(melyth.engine.perform_press_plan(plan?))
}

fn flipped_summary_collapse(melyth: &mut MelythEngine, kind: AnimationEditorKind, area: &str) -> PreferenceDefaults {
    let editor = animation_editor_of(kind);
    let mut settings = melyth.engine.published_snapshot().animation_area().settings(area, editor);

    settings.summary_collapsed = !settings.summary_collapsed;

    updated_area_settings(melyth, area, editor, settings)
}

fn updated_area_settings(
    melyth: &mut MelythEngine,
    area: &str,
    editor: AnimationEditor,
    settings: AnimationAreaSettings,
) -> PreferenceDefaults {
    let request = AnimationAreaEngineRequest::AnimationAreaUpdateSettings { area: area.to_owned(), editor, settings };

    match melyth.engine.answer_animation_area_request(request) {
        Ok(AnimationAreaEngineReply::AnimationAreaUpdateSettings { changed_preferences, .. }) => changed_preferences,
        _ => PreferenceDefaults::default(),
    }
}

fn change_area_setting(
    melyth: &mut MelythEngine,
    kind: AnimationEditorKind,
    area: &str,
    setting: AreaSetting,
    shown: &ShownValue,
) -> Option<PreferenceDefaults> {
    let editor = animation_editor_of(kind);
    let mut settings = melyth.engine.published_snapshot().animation_area().settings(area, editor);

    match setting {
        AreaSetting::OnlySelected => settings.only_selected = flag_of(shown)?,
        AreaSetting::ShowHidden => settings.show_hidden = flag_of(shown)?,
        AreaSetting::OnlyErrors => settings.only_errors = flag_of(shown)?,
        AreaSetting::Search => settings.search = text_of(shown)?.to_owned(),
        AreaSetting::ShowMissingNla => settings.show_missing_nla = flag_of(shown)?,
        AreaSetting::OnlySlotOfActive => settings.only_slot_of_active = flag_of(shown)?,
        AreaSetting::Normalize => settings.normalize = flag_of(shown)?,
        AreaSetting::AutoNormalize => settings.auto_normalize = flag_of(shown)?,
        AreaSetting::ShowsOverlays => settings.shows_overlays = flag_of(shown)?,
        AreaSetting::ShowsSceneStripRange => settings.shows_scene_strip_range = flag_of(shown)?,
        AreaSetting::Mode => settings.mode = named_of(text_of(shown)?)?,
        AreaSetting::Pivot => settings.pivot = named_of(text_of(shown)?)?,
    }

    Some(updated_area_settings(melyth, area, editor, settings))
}

fn change_tool_flag(melyth: &mut MelythEngine, flag: ToolFlag, on: bool) -> bool {
    let plan = change_tool_flag_plan(&*melyth.engine.published_snapshot(), flag, on);

    melyth.engine.perform_press_plan(plan)
}

fn store_area_preferences(melyth: &mut MelythEngine, changed: PreferenceDefaults) -> PreferenceDefaults {
    let request = AnimationAreaEngineRequest::AnimationAreaStoreDefaults { defaults: changed.clone() };

    let _ = melyth.engine.answer_animation_area_request(request);

    changed
}

pub fn apply_animation_editors_property(
    melyth: &mut MelythEngine,
    kind: AnimationEditorKind,
    area: &str,
    path: &str,
    (shown, gesture): (&ShownValue, Option<u64>),
) -> AnimationEditorsOutcome {
    let Some(property) = EditorProperty::of_path(path) else {
        let plan = FieldPath::of_path(path)
            .and_then(|field| field_path_plan(&*melyth.engine.published_snapshot(), kind, area, &field, shown));
        let applied = perform_plan(melyth, plan);

        return AnimationEditorsOutcome::of_applied(applied.unwrap_or(false));
    };

    let applied = match property {
        EditorProperty::Area(setting) => {
            return change_area_setting(melyth, kind, area, setting, shown)
                .map_or_else(AnimationEditorsOutcome::default, AnimationEditorsOutcome::with_preferences);
        }
        EditorProperty::ShowCursor => {
            return flag_of(shown).map_or_else(AnimationEditorsOutcome::default, |flag| {
                let mut changed = PreferenceDefaults::default();

                changed.set(&shows_cursor_key(area), flag);

                AnimationEditorsOutcome::with_preferences(store_area_preferences(melyth, changed))
            });
        }
        EditorProperty::CursorValue => {
            return number_of(shown).map_or_else(AnimationEditorsOutcome::default, |number| {
                let mut changed = PreferenceDefaults::default();

                changed.set(&cursor_value_key(area), number);

                AnimationEditorsOutcome::with_preferences(store_area_preferences(melyth, changed))
            });
        }
        EditorProperty::CursorFrame => Some(apply_property(melyth, FRAME_CURRENT_PATH, shown, gesture)),
        EditorProperty::Tool(flag) => flag_of(shown).map(|on| change_tool_flag(melyth, flag, on)),
        EditorProperty::Curve(_) | EditorProperty::Key(_) | EditorProperty::Driver(_) => {
            change_active_curve(melyth, kind, area, &AnimationCurveEdit::Property(property, shown))
        }
        EditorProperty::Strip(field) => change_active_strip(melyth, &StripEdit::Field(field, shown)),
        EditorProperty::ActionRange(field) => change_action_range(melyth, kind, field, shown),
        EditorProperty::AssignedAction => assign_action(melyth, kind, area, shown),
        EditorProperty::AnimData(field) => change_anim_data(melyth, field, shown),
        EditorProperty::SlotName => rename_slot(melyth, shown),
        EditorProperty::ShapeKey(field) => change_shape_key(melyth, field, shown),
        EditorProperty::AddModifier(owner) => {
            let plan = add_modifier_plan(&*melyth.engine.published_snapshot(), kind, area, owner, shown);

            perform_plan(melyth, plan)
        }
        EditorProperty::KeySliderFactor => number_of(shown).map(|factor| {
            let request =
                AnimationAreaEngineRequest::KeySliderSetFactor { area: area.to_owned(), factor: f64::from(factor) };
            answer_area_request(melyth, request)
        }),
    };

    AnimationEditorsOutcome::of_applied(applied.unwrap_or(false))
}
