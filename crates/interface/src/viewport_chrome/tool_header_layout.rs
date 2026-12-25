use std::collections::HashMap;

use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::panel_row::RegionLayout;
use crate::viewport_chrome::bevel_profile::{
    CUSTOM_PROFILE_TYPE, PROFILE_CURVE_KEY, TOOL_PROFILE_CONTROL_ID, with_profile_curve,
};
use crate::viewport_chrome::last_operation_fields::{
    AXIS_SEPARATOR, FieldControl, OperationField, tool_header_fields_of,
};
use crate::viewport_chrome::last_operation_layout::{FieldForm, FieldPaths, shown_for, write_shown_field};
use crate::viewport_chrome::setting_path::SettingOwner;
use crate::viewport_chrome::setting_path::{CUSTOM_ORIENTATION_PREFIX, HEADER_SETTING_PREFIX};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_popup_kind::TOOL_HEADER_PANEL_ID;

pub const ORIENTATION_KEY: &str = "orientation";
pub const SELECT_MODE_KEY: &str = "select_mode";

pub fn tool_header_path(key: &str) -> String {
    format!("{HEADER_SETTING_PREFIX}{key}")
}

pub fn tool_header_axis_path(key: &str, axis: usize) -> String {
    format!("{HEADER_SETTING_PREFIX}{key}{AXIS_SEPARATOR}{axis}")
}

pub const HEADER_PATHS: FieldPaths<'static> =
    FieldPaths { path_of: &tool_header_path, axis_path_of: &tool_header_axis_path };

pub fn tool_header_orientation_options(custom_names: &[String]) -> Vec<ChoiceOption> {
    let listed = tool_header_fields_of("gizmo.move")
        .and_then(|fields| fields.iter().find(|field| field.key == ORIENTATION_KEY))
        .map(|field| match &field.control {
            FieldControl::Listed { options } | FieldControl::Choice { options } => options.clone(),
            _ => Vec::new(),
        })
        .unwrap_or_default();

    listed
        .into_iter()
        .map(|(identifier, label)| ChoiceOption {
            identifier: identifier.to_owned(),
            label: label.to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .chain(custom_names.iter().map(|name| ChoiceOption {
            identifier: format!("{CUSTOM_ORIENTATION_PREFIX}{name}"),
            label: name.clone(),
            icon: Some("OBJECT_ORIGIN".to_owned()),
            tooltip: None,
            arrives: None,
        }))
        .collect()
}

pub fn tool_header_fields(snapshot: &ViewportChromeSnapshot) -> Vec<&'static OperationField> {
    snapshot
        .panels
        .tool_header
        .kinds
        .iter()
        .filter_map(|kind| tool_header_fields_of(kind))
        .flat_map(|fields| fields.iter())
        .collect()
}

pub fn tool_header_values(snapshot: &ViewportChromeSnapshot) -> HashMap<String, ShownValue> {
    let mut values: HashMap<String, ShownValue> = snapshot
        .panels
        .values
        .iter()
        .filter(|(path, _)| SettingOwner::parse(path) == SettingOwner::Header)
        .map(|(path, shown)| (path.clone(), shown.clone()))
        .collect();

    for field in tool_header_fields(snapshot) {
        if field.control == FieldControl::Axes {
            for (axis, fallback) in field.axis_defaults().into_iter().enumerate() {
                let path = tool_header_axis_path(field.key, axis);
                let shown = match snapshot.panels.values.get(&path) {
                    Some(ShownValue::Flag(flag)) => *flag,
                    _ => fallback,
                };

                values.insert(path, ShownValue::Flag(shown));
            }

            continue;
        }

        let path = tool_header_path(field.key);
        let shown = shown_for(field, snapshot.panels.values.get(&path));

        values.insert(path, shown);
    }

    values
}

const LIVE_CONTROL_KEY: &str = "live.control:";

pub fn tool_header_popup_layout(snapshot: &ViewportChromeSnapshot) -> RegionLayout {
    let values = tool_header_values(snapshot);
    let mut form = FieldForm::new(TOOL_HEADER_PANEL_ID, "", "headless");

    for (index, row) in snapshot.panels.tool_header.live_rows.iter().enumerate() {
        let key = format!("{LIVE_CONTROL_KEY}{index}");

        form.values = std::mem::take(&mut form.values).with_control(&key, row.control.clone());
        form.line(0, "bound_property", &[&row.path, &row.label, &key, row.icon.as_deref().unwrap_or_default()]);
    }

    for field in tool_header_fields(snapshot) {
        write_shown_field(&mut form, snapshot, field, &values, &HEADER_PATHS);
    }

    let custom_bevel = snapshot.panels.tool_header.kinds.iter().any(|kind| kind == "edit_mesh.bevel")
        && matches!(
            values.get(&tool_header_path("edit_mesh.bevelProfileType")),
            Some(ShownValue::Choice(chosen) | ShownValue::Text(chosen)) if chosen == CUSTOM_PROFILE_TYPE
        );

    if let Some(profile) = snapshot.panels.tool_header.bevel_profile.as_ref().filter(|_| custom_bevel) {
        form.values = with_profile_curve(std::mem::take(&mut form.values), profile);
        form.line(0, "curve", &[TOOL_PROFILE_CONTROL_ID, PROFILE_CURVE_KEY]);
    }

    let panels: Vec<_> = form.panel().into_iter().collect();

    RegionLayout { panels: panels.into(), property_split: true }
}
