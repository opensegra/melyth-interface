use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::animation_editors::animation_edit_press::{
    assign_action_plan, change_action_range_plan, change_active_curve_plan, change_active_strip_plan,
    change_anim_data_plan, rename_slot_plan,
};

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::editor_property::{ActionRangeField, AnimDataField, ShapeKeyField};

use melyth_interface::animation_editors::melyth_animation_editors_edits::{AnimationCurveEdit, StripEdit};
use melyth_interface::animation_editors::shape_key_sidebar::change_shape_key_plan;

pub fn change_active_curve(
    melyth: &mut MelythEngine,
    kind: AnimationEditorKind,
    area: &str,
    edit: &AnimationCurveEdit<'_>,
) -> Option<bool> {
    let plan = change_active_curve_plan(&*melyth.engine.published_snapshot(), kind, area, edit)?;

    Some(melyth.engine.perform_press_plan(plan))
}

pub fn change_active_strip(melyth: &mut MelythEngine, edit: &StripEdit<'_>) -> Option<bool> {
    let plan = change_active_strip_plan(&*melyth.engine.published_snapshot(), edit)?;

    Some(melyth.engine.perform_press_plan(plan))
}

pub fn change_action_range(
    melyth: &mut MelythEngine,
    kind: AnimationEditorKind,
    field: ActionRangeField,
    shown: &ShownValue,
) -> Option<bool> {
    let plan = change_action_range_plan(&*melyth.engine.published_snapshot(), kind, field, shown)?;

    Some(melyth.engine.perform_press_plan(plan))
}

pub fn assign_action(
    melyth: &mut MelythEngine,
    kind: AnimationEditorKind,
    area: &str,
    shown: &ShownValue,
) -> Option<bool> {
    let plan = assign_action_plan(&*melyth.engine.published_snapshot(), kind, area, shown)?;

    Some(melyth.engine.perform_press_plan(plan))
}

pub fn change_anim_data(melyth: &mut MelythEngine, field: AnimDataField, shown: &ShownValue) -> Option<bool> {
    let plan = change_anim_data_plan(&*melyth.engine.published_snapshot(), field, shown)?;

    Some(melyth.engine.perform_press_plan(plan))
}

pub fn change_shape_key(melyth: &mut MelythEngine, field: ShapeKeyField, shown: &ShownValue) -> Option<bool> {
    let plan = change_shape_key_plan(&*melyth.engine.published_snapshot(), field, shown)?;

    Some(melyth.engine.perform_press_plan(plan))
}

pub fn rename_slot(melyth: &mut MelythEngine, shown: &ShownValue) -> Option<bool> {
    let plan = rename_slot_plan(&*melyth.engine.published_snapshot(), shown)?;

    Some(melyth.engine.perform_press_plan(plan))
}
