use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::enum_choices::{enum_choices_of, enum_options_of};
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::panels::panel_row::{PanelLayout, RegionLayout};
use crate::viewport_chrome::chrome_forms::{SIDEBAR_PANELS_FORM, form_panel};
use crate::viewport_chrome::setting_path::{LIST_MEMBER_SEPARATOR, listed_members};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;

pub const SNAP_TARGETS_PATH: &str = "tool.snap_elements_base";
pub const SNAP_INDIVIDUAL_PATH: &str = "tool.snap_elements_individual";
pub const PIVOT_PATH: &str = "tool.transform_pivot_point";
pub const ORIENTATION_PATH: &str = "tool.transform_orientation";

pub const SNAP_TARGETS_PROPERTY: &str = "ToolSettings.snap_elements_base";
pub const SNAP_INDIVIDUAL_PROPERTY: &str = "ToolSettings.snap_elements_individual";
pub const PIVOT_PROPERTY: &str = "ToolSettings.transform_pivot_point";
pub const ORIENTATION_PROPERTY: &str = "TransformOrientationSlot.type";

fn member_path(list_path: &str, member: &str) -> String {
    format!("{list_path}{LIST_MEMBER_SEPARATOR}{member}")
}

pub fn insert_list_members(values: &mut HashMap<String, ShownValue>, list_path: &str, members: &[&str]) {
    let chosen: Vec<String> = values
        .get(list_path)
        .map(|shown| listed_members(shown).into_iter().map(str::to_owned).collect())
        .unwrap_or_default();

    for member in members {
        let flag = chosen.iter().any(|picked| picked == member);

        values.insert(member_path(list_path, member), ShownValue::Flag(flag));
    }
}

pub fn expanded_transform_values(values: &HashMap<String, ShownValue>) -> HashMap<String, ShownValue> {
    let mut expanded = values.clone();
    let targets: Vec<&str> = enum_choices_of(SNAP_TARGETS_PROPERTY).iter().map(|choice| choice.identifier).collect();
    let individual: Vec<&str> =
        enum_choices_of(SNAP_INDIVIDUAL_PROPERTY).iter().map(|choice| choice.identifier).collect();

    insert_list_members(&mut expanded, SNAP_TARGETS_PATH, &targets);
    insert_list_members(&mut expanded, SNAP_INDIVIDUAL_PATH, &individual);

    expanded
}

pub fn pivot_layout(_snapshot: &ViewportChromeSnapshot) -> RegionLayout {
    let values = AppWindowSnapshot::default()
        .with_text("pivot.path", PIVOT_PATH)
        .with_control("pivot.grid", PropertyControl::ChoiceGrid { options: enum_options_of(PIVOT_PROPERTY), columns: 1 });
    let panels: Vec<PanelLayout> = form_panel(SIDEBAR_PANELS_FORM, "pivot_point", &values)
        .map(|panel| PanelLayout { id: "VIEW3D_PT_pivot_point".to_owned(), ..panel })
        .into_iter()
        .collect();

    RegionLayout { panels: panels.into(), property_split: false }
}
