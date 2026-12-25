use melyth_action_values::curves::geometry::KnotsMode;
use melyth_action_values::curves::selected_curves::{SelectedCurveSetting, SelectedCurveStatus, SharedSetting};
use melyth_action_values::grease_pencil::stroke_attributes::StrokeCap;
use melyth_actions::actions_curves::curves_actions::CurveAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::region::clip_editor_rows::choice_row;
use crate::region::live_property::LiveProperty;
use crate::region::text_editor_rows::{settable_row, whole_number_control, whole_number_of};

const CURVES_PREFIX: &str = "SelectedCurves.";
const KNOT_CHOICES: [(&str, &str, KnotsMode); 5] = [
    ("NORMAL", "Normal", KnotsMode::Normal),
    ("ENDPOINT", "Endpoint", KnotsMode::Endpoint),
    ("BEZIER", "Bézier", KnotsMode::Bezier),
    ("ENDPOINT_BEZIER", "Endpoint Bézier", KnotsMode::EndpointBezier),
    ("CUSTOM", "Custom", KnotsMode::Custom),
];
const CAP_CHOICES: [(&str, &str, StrokeCap); 2] =
    [("ROUND", "Round", StrokeCap::Round), ("FLAT", "Flat", StrokeCap::Flat)];
const ORDERS: (f64, f64) = (2.0, 6.0);
const RESOLUTIONS: (f64, f64) = (1.0, 64.0);
const LARGEST_SCALE: f64 = 1000.0;
const PRECISION: u8 = 3;
const SCALE_STEP: f64 = 0.01;

fn whole_row(setting: SharedSetting<i32>, (minimum, maximum): (f64, f64)) -> LiveProperty {
    settable_row(ShownValue::Whole(i64::from(setting.value)), whole_number_control(minimum, maximum))
}

fn factor_row(setting: SharedSetting<f32>) -> LiveProperty {
    let control = PropertyControl::Slider { minimum: 0.0, maximum: 1.0, precision: PRECISION, unit: None };

    settable_row(ShownValue::Real(f64::from(setting.value)), control)
}

fn scale_row(setting: SharedSetting<f32>) -> LiveProperty {
    let control = PropertyControl::Number {
        minimum: 0.0,
        maximum: LARGEST_SCALE,
        step: SCALE_STEP,
        precision: PRECISION,
        unit: None,
        soft_range: None,
    };

    settable_row(ShownValue::Real(f64::from(setting.value)), control)
}

pub fn selected_curve_row(status: &SelectedCurveStatus, path: &str) -> Option<LiveProperty> {
    let field = path.strip_prefix(CURVES_PREFIX)?;

    match field {
        "cyclic" => return Some(settable_row(ShownValue::Flag(status.cyclic.value), PropertyControl::Toggle)),
        "knots_mode" => return Some(choice_row(&KNOT_CHOICES, status.knots_mode.value)),
        "order" => return Some(whole_row(status.order, ORDERS)),
        "resolution" => return Some(whole_row(status.resolution, RESOLUTIONS)),
        _ => {}
    }

    let stroke = status.stroke?;

    Some(match field {
        "fill_opacity" => factor_row(stroke.fill_opacity),
        "start_cap" => choice_row(&CAP_CHOICES, stroke.start_cap.value),
        "end_cap" => choice_row(&CAP_CHOICES, stroke.end_cap.value),
        "softness" => factor_row(stroke.softness),
        "u_scale" => scale_row(stroke.u_scale),
        "aspect_ratio" => scale_row(stroke.aspect_ratio),
        _ => return None,
    })
}

pub fn selected_curve_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    if !path.starts_with(CURVES_PREFIX) {
        return None;
    }

    selected_curve_row(&engine.selected_curve_status()?, path)
}

fn chosen_kind<Kind: Copy>(choices: &[(&str, &str, Kind)], shown: &ShownValue) -> Option<Kind> {
    let ShownValue::Choice(chosen) = shown else { return None };

    choices.iter().find(|(identifier, _, _)| identifier == chosen).map(|(_, _, kind)| *kind)
}

fn real_of(shown: &ShownValue) -> Option<f32> {
    match shown {
        ShownValue::Real(real) => Some(*real as f32),
        ShownValue::Whole(whole) => Some(*whole as f32),
        _ => None,
    }
}

fn whole_of(shown: &ShownValue) -> Option<i32> {
    i32::try_from(whole_number_of(shown)?).ok()
}

fn changed_setting(field: &str, shown: &ShownValue) -> Option<SelectedCurveSetting> {
    Some(match field {
        "cyclic" => {
            let ShownValue::Flag(closed) = shown else { return None };

            SelectedCurveSetting::Cyclic(*closed)
        }
        "knots_mode" => SelectedCurveSetting::KnotsMode(chosen_kind(&KNOT_CHOICES, shown)?),
        "order" => SelectedCurveSetting::Order(whole_of(shown)?),
        "resolution" => SelectedCurveSetting::Resolution(whole_of(shown)?),
        "fill_opacity" => SelectedCurveSetting::FillOpacity(real_of(shown)?),
        "start_cap" => SelectedCurveSetting::StartCap(chosen_kind(&CAP_CHOICES, shown)?),
        "end_cap" => SelectedCurveSetting::EndCap(chosen_kind(&CAP_CHOICES, shown)?),
        "softness" => SelectedCurveSetting::Softness(real_of(shown)?),
        "u_scale" => SelectedCurveSetting::UScale(real_of(shown)?),
        "aspect_ratio" => SelectedCurveSetting::AspectRatio(real_of(shown)?),
        _ => return None,
    })
}

pub fn selected_curve_request(path: &str, shown: &ShownValue, gesture: Option<u64>) -> Option<Action> {
    let setting = changed_setting(path.strip_prefix(CURVES_PREFIX)?, shown)?;

    Some(Action::Curve(CurveAction::SetSelectedCurves { setting, gesture }))
}

pub fn selected_curve_poll_reads(status: Option<&SelectedCurveStatus>) -> [(&'static str, ShownValue); 14] {
    let status = status.copied().unwrap_or_default();
    let stroke = status.stroke.unwrap_or_default();
    let count = |curves: usize| ShownValue::Whole(i64::try_from(curves).unwrap_or(i64::MAX));

    [
        ("SelectedCurves.curve_count", count(status.curve_count)),
        ("SelectedCurves.nurbs_count", count(status.nurbs_count)),
        ("SelectedCurves.poly_count", count(status.poly_count)),
        ("SelectedCurves.has_strokes", ShownValue::Flag(status.stroke.is_some())),
        ("SelectedCurves.mixed_cyclic", ShownValue::Flag(status.cyclic.mixed)),
        ("SelectedCurves.mixed_knots_mode", ShownValue::Flag(status.knots_mode.mixed)),
        ("SelectedCurves.mixed_order", ShownValue::Flag(status.order.mixed)),
        ("SelectedCurves.mixed_resolution", ShownValue::Flag(status.resolution.mixed)),
        ("SelectedCurves.mixed_fill_opacity", ShownValue::Flag(stroke.fill_opacity.mixed)),
        ("SelectedCurves.mixed_start_cap", ShownValue::Flag(stroke.start_cap.mixed)),
        ("SelectedCurves.mixed_end_cap", ShownValue::Flag(stroke.end_cap.mixed)),
        ("SelectedCurves.mixed_softness", ShownValue::Flag(stroke.softness.mixed)),
        ("SelectedCurves.mixed_u_scale", ShownValue::Flag(stroke.u_scale.mixed)),
        ("SelectedCurves.mixed_aspect_ratio", ShownValue::Flag(stroke.aspect_ratio.mixed)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::curves::selected_curves::SelectedStrokeStatus;

    fn nurbs_status() -> SelectedCurveStatus {
        SelectedCurveStatus {
            curve_count: 2,
            nurbs_count: 2,
            order: SharedSetting { value: 4, mixed: true },
            ..SelectedCurveStatus::default()
        }
    }

    #[test]
    fn the_stroke_rows_belong_to_grease_pencil_alone() {
        let curves = nurbs_status();
        let strokes = SelectedCurveStatus { stroke: Some(SelectedStrokeStatus::default()), ..curves };

        assert_eq!(
            selected_curve_row(&curves, "SelectedCurves.order").map(|row| row.value),
            Some(ShownValue::Whole(4))
        );
        assert!(selected_curve_row(&curves, "SelectedCurves.softness").is_none());
        assert!(selected_curve_row(&strokes, "SelectedCurves.softness").is_some_and(|row| row.settable));
        assert!(selected_curve_row(&strokes, "Spline.order_u").is_none());
    }

    #[test]
    fn a_row_changes_its_own_setting_in_the_drag_s_gesture() {
        let request = selected_curve_request("SelectedCurves.order", &ShownValue::Real(5.0), Some(9));
        let caps = selected_curve_request("SelectedCurves.end_cap", &ShownValue::Choice("FLAT".to_owned()), None);

        assert_eq!(
            request,
            Some(Action::Curve(CurveAction::SetSelectedCurves {
                setting: SelectedCurveSetting::Order(5),
                gesture: Some(9)
            }))
        );
        assert_eq!(
            caps,
            Some(Action::Curve(CurveAction::SetSelectedCurves {
                setting: SelectedCurveSetting::EndCap(StrokeCap::Flat),
                gesture: None
            }))
        );
        assert!(selected_curve_request("SelectedCurves.cyclic", &ShownValue::Real(1.0), None).is_none());
    }

    #[test]
    fn the_polls_tell_an_empty_selection_and_mixed_settings() {
        let empty = selected_curve_poll_reads(None);
        let mixed = selected_curve_poll_reads(Some(&nurbs_status()));

        assert!(empty.contains(&("SelectedCurves.curve_count", ShownValue::Whole(0))));
        assert!(mixed.contains(&("SelectedCurves.mixed_order", ShownValue::Flag(true))));
        assert!(mixed.contains(&("SelectedCurves.has_strokes", ShownValue::Flag(false))));
    }
}
