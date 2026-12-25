use melyth_engine_session::snapshot_reads::SnapshotReads;
use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_actions::operator_ids::{Action, ComposedAction};
use melyth_engine_view::engine_view_core::blender_axes::view_aligned_rotation;
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::viewport_chrome::last_operation_fields::AXIS_SEPARATOR;
use melyth_interface::viewport_chrome::last_operation_layout::NODE_TOOL_INPUT_PREFIX;
use melyth_interface::viewport_chrome::melyth_viewport_operation_glue::{
    ACTION_FIELD, ADD_KIND_PREFIX, ALIGN_KEY, DESELECT_CHOICE, DIMENSIONS_MODE_KEY, EXTERIOR_INTERIOR_MODE,
    EXTERIOR_RADIUS_KEY, INTERIOR_RADIUS_KEY, RANDOM_ACTION_KEY, ROTATION_KEY, TORUS_BY_EXTERIOR_AND_INTERIOR,
    USE_VIEW_KEY, VIEW_ROTATION_KEY, changed_axis, changed_field, changed_node_input, changed_torus_radius, text_at,
};
use melyth_interface::viewport_chrome::setting_path::DEGREES_SUFFIX;
use std::sync::atomic::Ordering;

fn view_rotation_of(melyth: &MelythEngine, view: Option<u32>) -> Option<ShownValue> {
    let shown = view.and_then(|view| melyth.views.get(&view))?;

    Some(ShownValue::Reals(shown.camera.rotation.to_array().into_iter().map(f64::from).collect()))
}

fn aligned_rotation_of(melyth: &mut MelythEngine, view: Option<u32>, align: &str) -> ShownValue {
    let radians = match align {
        "view" => view
            .and_then(|view| melyth.views.get(&view))
            .map(|shown| view_aligned_rotation(&shown.camera))
            .unwrap_or([0.0, 0.0, 0.0]),
        "cursor" => melyth.engine.published_snapshot().cursor().reference_euler_radians,
        _ => [0.0, 0.0, 0.0],
    };

    ShownValue::Reals(radians.into_iter().map(f64::from).collect())
}

fn changed_operation(
    melyth: &mut MelythEngine,
    view: Option<u32>,
    operation: &mut Action,
    kind: &str,
    key: &str,
    shown: &ShownValue,
) -> Option<bool> {
    if let Some((base, axis)) = key.split_once(AXIS_SEPARATOR) {
        return Some(changed_axis(operation, base, axis, shown));
    }
    if let Some(identifier) = key.strip_prefix(NODE_TOOL_INPUT_PREFIX) {
        return Some(changed_node_input(&*melyth.engine.published_snapshot(), operation, identifier, shown));
    }
    if let Some(base) = key.strip_suffix(DEGREES_SUFFIX) {
        let ShownValue::Real(degrees) = shown else { return Some(false) };

        return Some(operation.set_field(base, &ShownValue::Real(degrees.to_radians())));
    }

    match (key, shown) {
        (RANDOM_ACTION_KEY, ShownValue::Choice(choice)) => {
            Some(operation.set_field("deselect", &ShownValue::Flag(choice == DESELECT_CHOICE)))
        }
        (USE_VIEW_KEY, ShownValue::Flag(flag)) => {
            let rotation = if *flag { view_rotation_of(melyth, view) } else { None };

            Some(operation.set_field(VIEW_ROTATION_KEY, &rotation.unwrap_or(ShownValue::Missing)))
        }
        (EXTERIOR_RADIUS_KEY | INTERIOR_RADIUS_KEY, _) => Some(changed_torus_radius(operation, key, shown)),
        (ALIGN_KEY, ShownValue::Choice(align)) if kind.starts_with(ADD_KIND_PREFIX) => {
            let rotation = aligned_rotation_of(melyth, view, align);

            Some(
                operation.set_field(ALIGN_KEY, &ShownValue::Choice(align.clone()))
                    && operation.set_field(ROTATION_KEY, &rotation),
            )
        }
        _ => changed_field(operation, kind, key, shown),
    }
}

pub fn apply_special_operation_setting(
    melyth: &mut MelythEngine,
    view: Option<u32>,
    key: &str,
    shown: &ShownValue,
) -> Option<bool> {
    if key == DIMENSIONS_MODE_KEY {
        let by_exterior = matches!(shown, ShownValue::Choice(mode) if mode == EXTERIOR_INTERIOR_MODE);

        TORUS_BY_EXTERIOR_AND_INTERIOR.store(by_exterior, Ordering::Relaxed);

        return Some(true);
    }

    let snapshot = melyth.engine.published_snapshot();
    let mut operation = snapshot.shown_operation().filter(|last| last.is_current)?.action.clone();
    let kind = text_at(&operation, ACTION_FIELD)?;
    let changed = changed_operation(melyth, view, &mut operation, &kind, key, shown)?;

    if !changed {
        return Some(false);
    }

    let adjusted = Action::Composed(ComposedAction::AdjustLastOperation { operation: Box::new(operation) });

    Some(melyth.engine.start_or_apply_action(adjusted).is_ok())
}
