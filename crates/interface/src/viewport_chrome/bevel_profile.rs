use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::CurvePoints;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::{CURVE_GROUND, CURVE_LINE, CURVE_POINTS, CURVE_SELECTED, CURVE_VIEW};

pub const TOOL_PROFILE_CONTROL_ID: &str = "viewport.bevel_profile.tool";
pub const OPERATION_PROFILE_CONTROL_ID: &str = "viewport.bevel_profile.operation";
pub const CUSTOM_PROFILE_TYPE: &str = "custom";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProfileCurveFacts {
    pub curve: CurvePoints,
    pub view: [f32; 4],
}

pub const PROFILE_CURVE_KEY: &str = "bevel.profile";

pub fn with_profile_curve(values: AppWindowSnapshot, facts: &ProfileCurveFacts) -> AppWindowSnapshot {
    let axes_of = |points: &[[f32; 2]]| -> ShownValue {
        ShownValue::Reals(points.iter().flat_map(|point| point.map(f64::from)).collect())
    };
    let view = facts.view.iter().map(|edge| f64::from(*edge)).collect();

    values
        .with_value(&format!("{PROFILE_CURVE_KEY}{CURVE_POINTS}"), axes_of(&facts.curve.points))
        .with_value(&format!("{PROFILE_CURVE_KEY}{CURVE_LINE}"), axes_of(&facts.curve.line))
        .with_value(&format!("{PROFILE_CURVE_KEY}{CURVE_GROUND}"), axes_of(&facts.curve.ground))
        .with_value(&format!("{PROFILE_CURVE_KEY}{CURVE_SELECTED}"), ShownValue::Flags(facts.curve.selected.clone()))
        .with_value(&format!("{PROFILE_CURVE_KEY}{CURVE_VIEW}"), ShownValue::Reals(view))
}
