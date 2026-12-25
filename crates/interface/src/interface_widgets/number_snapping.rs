use crate::hit_path::region_event::KeyModifiers;
use melyth_interface_draw::property_units::DisplayUnit;

pub const SMALL_SNAP_FACTOR: f64 = 0.1;
pub const WHOLE_SNAP_STEP: f64 = 10.0;
pub const SMALL_WHOLE_SNAP_STEP: f64 = 100.0;
pub const WIDEST_SNAPPED_RANGE: f64 = 20.0;
pub const FINE_SNAP_RANGE: f64 = 2.10;
pub const PLAIN_SNAP_RANGE: f64 = 21.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapStrength {
    Off,
    Plain,
    Small,
}

impl SnapStrength {
    pub fn of_modifiers(modifiers: KeyModifiers) -> Self {
        match (modifiers.control, modifiers.shift) {
            (false, _) => Self::Off,
            (true, false) => Self::Plain,
            (true, true) => Self::Small,
        }
    }
}

fn unit_scalar(unit: DisplayUnit<'_>) -> f64 {
    match unit {
        DisplayUnit::Rotation => std::f64::consts::PI / 180.0,
        _ => 1.0,
    }
}

pub fn snapped_real(number: f64, minimum: f64, maximum: f64, unit: DisplayUnit<'_>, snap: SnapStrength) -> f64 {
    if snap == SnapStrength::Off || number == minimum || number == maximum {
        return number;
    }

    let scalar = unit_scalar(unit);
    let in_unit = number / scalar;
    let mut range = (maximum - minimum) / scalar;

    if range >= PLAIN_SNAP_RANGE && unit != DisplayUnit::Rotation {
        range = WIDEST_SNAPPED_RANGE;
    }

    let factor = if snap == SnapStrength::Small { SMALL_SNAP_FACTOR } else { 1.0 };
    let snapped = if range < FINE_SNAP_RANGE {
        (in_unit * 10.0 / factor).round() * 0.1 * factor
    } else if range < PLAIN_SNAP_RANGE {
        (in_unit / factor).round() * factor
    } else {
        (in_unit * 0.1 / factor).round() * 10.0 * factor
    };

    snapped * scalar
}

pub fn snapped_whole(number: f64, minimum: f64, maximum: f64, snap: SnapStrength) -> f64 {
    if number == minimum || number == maximum {
        return number;
    }

    let step = match snap {
        SnapStrength::Off => return number,
        SnapStrength::Plain => WHOLE_SNAP_STEP,
        SnapStrength::Small => SMALL_WHOLE_SNAP_STEP,
    };

    (number / step).trunc() * step
}

pub fn snapped_slider_real(number: f64, range: f64, fine: bool) -> f64 {
    let increment = if range < FINE_SNAP_RANGE {
        0.1
    } else if range < PLAIN_SNAP_RANGE {
        1.0
    } else {
        10.0
    };
    let stepped = if fine { increment * SMALL_SNAP_FACTOR } else { increment };

    (number / stepped).round() * stepped
}
