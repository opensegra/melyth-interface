use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::{CURVE_POINTS, CURVE_SELECTED, CURVE_VIEW};

pub const TOOL_PROFILE_CONTROL_ID: &str = "viewport.bevel_profile.tool";
pub const OPERATION_PROFILE_CONTROL_ID: &str = "viewport.bevel_profile.operation";
pub const CUSTOM_PROFILE_TYPE: &str = "custom";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProfileCurveFacts {
    pub points: Vec<[f32; 2]>,
    pub selected: Vec<bool>,
    pub view: [f32; 4],
}

pub const PROFILE_CURVE_KEY: &str = "bevel.profile";

pub fn with_profile_curve(values: AppWindowSnapshot, facts: &ProfileCurveFacts) -> AppWindowSnapshot {
    let points = facts.points.iter().flat_map(|point| point.iter().map(|axis| f64::from(*axis))).collect();
    let view = facts.view.iter().map(|edge| f64::from(*edge)).collect();

    values
        .with_value(&format!("{PROFILE_CURVE_KEY}{CURVE_POINTS}"), ShownValue::Reals(points))
        .with_value(&format!("{PROFILE_CURVE_KEY}{CURVE_SELECTED}"), ShownValue::Flags(facts.selected.clone()))
        .with_value(&format!("{PROFILE_CURVE_KEY}{CURVE_VIEW}"), ShownValue::Reals(view))
}
