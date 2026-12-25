use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

pub const PRECISION_FLOAT_SCALE: f64 = 0.01;
const HANDLE_WIDTH_SHARE_OF_WIDTH: f32 = 1.0 / 3.0;
const HANDLE_WIDTH_SHARE_OF_HEIGHT: f32 = 0.7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberZone {
    StepsDown,
    EditsText,
    StepsUp,
}

pub fn step_handle_width_points(rect: PointRect) -> f32 {
    (rect.width * HANDLE_WIDTH_SHARE_OF_WIDTH).min(rect.height * HANDLE_WIDTH_SHARE_OF_HEIGHT)
}

pub fn zone_at(rect: PointRect, point: RegionPoint) -> NumberZone {
    let handle = step_handle_width_points(rect);

    if point.x < rect.x + handle {
        return NumberZone::StepsDown;
    }

    if point.x > rect.max_x() - handle {
        return NumberZone::StepsUp;
    }

    NumberZone::EditsText
}

pub fn stepped_number(
    number: f64,
    step: f64,
    is_whole: bool,
    minimum: f64,
    maximum: f64,
    zone: NumberZone,
) -> Option<f64> {
    let amount = if is_whole { step.round().max(1.0) } else { step * PRECISION_FLOAT_SCALE };
    let wanted = match zone {
        NumberZone::StepsDown => number - amount,
        NumberZone::StepsUp => number + amount,
        NumberZone::EditsText => return None,
    };
    let clamped = wanted.clamp(minimum.min(maximum), maximum.max(minimum));

    (clamped != number).then_some(clamped)
}
