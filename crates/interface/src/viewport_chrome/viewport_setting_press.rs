use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::chrome_readings::chrome_mode_of;
use crate::viewport_chrome::melyth_viewport_chrome_snapshot::mode_toggle_action;
use crate::viewport_chrome::melyth_viewport_panels_glue::parse_orientation_slot;
use crate::viewport_chrome::setting_path::{ReflectedField, parse_reflected_field};
use melyth_action_values::document::preferences::profile_edits::ProfileEdit;
use melyth_action_values::document::preferences::profile_edits::ProfileOwner;
use melyth_action_values::document::property_owner_part_record::PropertyOwner;
use melyth_action_values::grease_pencil::tool::ToolSettings;
use melyth_action_values::grease_pencil::tool::TransformOrientation;
use melyth_action_values::io::export::custom_property::CustomValue;

use melyth_actions::data::DataAction;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::mesh::mesh_actions::mesh_action::MeshAction;

use melyth_actions::object::object_data_actions::object_data_action::ObjectDataAction;

use melyth_interface_draw::area_drag::{AreaDrag, AreaDragStep};

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use melyth_grease_pencil_core::project_values_settings_tools_tool::tool_settings::ToolSettingsRules;

use crate::viewport_chrome::melyth_viewport_chrome_snapshot::changed_struct;

use crate::viewport_chrome::melyth_viewport_panels_glue::changed_tool_extra;

use crate::viewport_chrome::melyth_viewport_panels_glue::median_change_of;
use crate::viewport_chrome::melyth_viewport_sidebar_glue::point_median_field;

use crate::viewport_chrome::setting_path::{
    CUSTOM_ORIENTATION_FIELD, CUSTOM_ORIENTATION_NAME, ROTATION_INCREMENT_FIELD, ROTATION_PRECISION_FIELD,
};

use melyth_actions::operator_ids::Action;
use melyth_actions::operator_ids::ComposedAction;

use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

use melyth_actions::press_plan::PressPlan;

pub fn operation_setting_plan(engine: &EngineSnapshot, key: &str, shown: &ShownValue) -> PressPlan {
    let Some(operation) = engine.last_operation().map(|last| last.action.clone()) else {
        return PressPlan::default();
    };
    let Some(operation) = changed_struct(&operation, key, shown) else { return PressPlan::default() };

    PressPlan::of_action(Action::Composed(ComposedAction::AdjustLastOperation { operation: Box::new(operation) }))
}

pub fn tool_setting_plan(engine: &EngineSnapshot, field: &str, shown: &ShownValue) -> PressPlan {
    let mut settings = engine.project().tool_settings().clone();
    let extra = changed_tool_extra(&mut settings, field, shown);
    let changed = match (field, shown) {
        _ if extra == Some(true) => settings,
        ("transform_orientation", ShownValue::Choice(choice))
            if parse_orientation_slot(choice, &settings)
                .is_some_and(|slot| slot.orientation == Some(TransformOrientation::Custom)) =>
        {
            let Some(slot) = parse_orientation_slot(choice, &settings) else { return PressPlan::default() };

            settings.transform_orientation = TransformOrientation::Custom;
            settings.custom_orientation = slot.custom_orientation;

            settings
        }
        (ROTATION_INCREMENT_FIELD, ShownValue::Real(radians)) => {
            settings.snap_rotation_increment_degrees = (*radians as f32).to_degrees();

            settings
        }
        (ROTATION_PRECISION_FIELD, ShownValue::Real(radians)) => {
            settings.snap_rotation_increment_precision_degrees = (*radians as f32).to_degrees();

            settings
        }
        (field, ShownValue::Text(name))
            if field.strip_prefix(CUSTOM_ORIENTATION_FIELD).and_then(|rest| rest.strip_prefix('.'))
                == Some(CUSTOM_ORIENTATION_NAME) =>
        {
            let index = settings.custom_orientation as usize;
            let Some(custom) = settings.custom_orientations.get_mut(index) else { return PressPlan::default() };

            name.clone_into(&mut custom.name);

            settings
        }
        _ => match changed_struct(&settings, field, shown) {
            Some(changed) => changed,
            None => return PressPlan::default(),
        },
    };
    let Some(validated) = changed.validated() else { return PressPlan::default() };

    PressPlan::of_action(Action::Data(DataAction::SetToolSettings { settings: Box::new(validated) }))
}

pub fn profile_edit_plan(engine: &EngineSnapshot, drag: &AreaDrag, adjusts_last_operation: bool) -> PressPlan {
    let [x_min, x_max, y_min, y_max] = engine.project().tool_settings().custom_bevel_profile.view;

    let (width_units, height_units) = (x_max - x_min, y_max - y_min);
    if width_units <= 0.0 || height_units <= 0.0 {
        return PressPlan::default();
    }

    let edit = match drag.step {
        AreaDragStep::Press => ProfileEdit::Click {
            x: x_min + drag.x * width_units,
            y: y_max - drag.y * height_units,
            pixels_per_unit: drag.width_points / width_units,
            interface_scale: 1.0,
            inserts: false,
            extends: false,
        },
        AreaDragStep::Drag => ProfileEdit::DragSelection {
            x: (drag.x - drag.from_x) * width_units,
            y: -(drag.y - drag.from_y) * height_units,
            snaps: false,
            precise: false,
        },
        AreaDragStep::Release => ProfileEdit::FinishDrag,
    };

    PressPlan::of_action(Action::Data(DataAction::EditCurveProfile {
        owner: ProfileOwner::ToolSettings,
        edit,
        gesture: Some(drag.gesture),
        adjusts_last_operation: Some(adjusts_last_operation),
    }))
}

pub fn tool_settings_plan(settings: ToolSettings) -> PressPlan {
    let Some(validated) = settings.validated() else { return PressPlan::default() };

    PressPlan::of_action(Action::Data(DataAction::SetToolSettings { settings: Box::new(validated) }))
}

pub fn point_median_setting_plan(
    field: &str,
    shown_value: &ShownValue,
    gesture: Option<u64>,
    global: bool,
) -> PressPlan {
    let (named, real, reals) = match (parse_reflected_field(field), shown_value) {
        (ReflectedField { name, in_degrees: true }, ShownValue::Real(degrees)) => {
            (name, Some(degrees.to_radians() as f32), None)
        }
        (ReflectedField { name, in_degrees: false }, ShownValue::Real(real)) => (name, Some(*real as f32), None),
        (ReflectedField { name, in_degrees: false }, ShownValue::Reals(reals)) => (name, None, Some(reals)),
        _ => return PressPlan::default(),
    };
    let Some(picked) = point_median_field(named, real, reals) else { return PressPlan::default() };

    PressPlan::of_action(Action::Interface(InterfaceAction::SetPointMedian {
        global,
        change: picked.change(),
        gesture,
    }))
}

pub fn custom_setting_plan(
    engine: &EngineSnapshot,
    name: &str,
    shown_value: &ShownValue,
    gesture: Option<u64>,
) -> PressPlan {
    let project = &engine.project();
    let Some(part) = project.active_part() else { return PressPlan::default() };

    let current = project
        .parts()
        .by_id(part)
        .and_then(|found| found.custom_properties.iter().find(|property| property.name == name))
        .map(|property| property.value.clone());
    let to = match (current, shown_value) {
        (Some(CustomValue::Int(_)), ShownValue::Real(real)) => CustomValue::Int(real.round() as i64),
        (Some(CustomValue::Int(_)), ShownValue::Whole(whole)) => CustomValue::Int(*whole),
        (Some(CustomValue::IntArray(_)), ShownValue::Reals(reals)) => {
            CustomValue::IntArray(reals.iter().map(|real| real.round() as i64).collect())
        }
        (_, ShownValue::Real(real)) => CustomValue::Float(*real),
        (_, ShownValue::Whole(whole)) => CustomValue::Float(*whole as f64),
        (_, ShownValue::Flag(flag)) => CustomValue::Bool(*flag),
        (_, ShownValue::Text(text)) => CustomValue::String(text.clone()),
        (_, ShownValue::Reals(reals)) => CustomValue::FloatArray(reals.clone()),
        _ => return PressPlan::default(),
    };

    PressPlan::of_action(Action::Data(DataAction::SetCustomProperty {
        owner: PropertyOwner::Object(part),
        name: name.to_owned(),
        to,
        gesture,
    }))
}

pub fn weight_setting_plan(group: &str, shown: &ShownValue, gesture: Option<u64>) -> PressPlan {
    let (Ok(group), ShownValue::Real(weight)) = (group.parse::<usize>(), shown) else { return PressPlan::default() };

    PressPlan::of_action(Action::ObjectData(ObjectDataAction::SetVertexWeight {
        part: None,
        group,
        weight: *weight as f32,
        gesture,
    }))
}

pub fn median_setting_plan(field: &str, shown: &ShownValue, gesture: Option<u64>, global: bool) -> PressPlan {
    let Some(change) = median_change_of(field, shown) else { return PressPlan::default() };

    PressPlan::of_action(Action::Mesh(MeshAction::SetElementMedian { global, change, gesture }))
}

pub fn mode_switch_plan(engine: &EngineSnapshot, target: ChromeMode) -> PressPlan {
    let current = chrome_mode_of(engine);
    let mut plan = PressPlan::default();

    if current == target {
        return plan;
    }

    for toggle in [mode_toggle_action(current), mode_toggle_action(target)].into_iter().flatten() {
        plan.act(toggle);
    }

    plan
}
