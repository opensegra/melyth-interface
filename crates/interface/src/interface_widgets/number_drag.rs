use crate::fields::panel_field::PanelField;
use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetId};
use crate::hit_path::region_event::KeyModifiers;
use melyth_interface_draw::layout_tree::{PropertyControl, SoftRange};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface_draw::property_units::DisplayUnit;

use crate::interface_widgets::number_snapping::{
    SnapStrength, WHOLE_SNAP_STEP, snapped_real, snapped_slider_real, snapped_whole,
};
use crate::interface_widgets::number_step_zones::PRECISION_FLOAT_SCALE;
use crate::interface_widgets::pointer_thresholds::PointerThresholds;
use crate::interface_widgets::shown_number::{read_shown_number, replace_shown_number};

pub const FINE_NUMBER_FACTOR: f64 = 0.1;
pub const FINE_SLIDER_FACTOR: f64 = 0.05;
pub const VECTOR_ELEMENT_STEP: f64 = 0.1;
const WIDE_WHOLE_RANGE: f64 = 256.0;
const MIDDLE_WHOLE_RANGE: f64 = 32.0;

fn dragged_range(minimum: f64, maximum: f64, soft_range: Option<SoftRange>, start_number: f64) -> (f64, f64) {
    let Some(soft) = soft_range else { return (minimum, maximum) };

    let soft_minimum = soft.minimum.max(minimum).min(start_number);
    let soft_maximum = soft.maximum.min(maximum).max(start_number);

    (soft_minimum, soft_maximum)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DragRule {
    Stepped { step: f64, minimum: f64, maximum: f64 },
    WholeSteps { minimum: f64, maximum: f64 },
    Proportional { minimum: f64, maximum: f64, width_points: f64 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct InterfaceNumberDrag {
    pub widget: WidgetId,
    pub field: PanelField,
    pub gesture: u64,
    pub element: Option<u8>,
    pub rule: DragRule,
    unit_token: Option<String>,
    thresholds: PointerThresholds,
    start_shown: ShownValue,
    start_number: f64,
    current_number: f64,
    press_point: RegionPoint,
    drag_start_x: f64,
    waiting_for_threshold: bool,
    changed: bool,
}

impl InterfaceNumberDrag {
    pub fn begin(target: &HitTarget, press_point: RegionPoint, gesture: u64) -> Option<Self> {
        let HitAction::SetProperty { field, control, current, element } = &target.action else {
            return None;
        };

        let start_number = read_shown_number(current, *element)?;
        let mut unit_token = None;
        let rule = match control {
            PropertyControl::Number { minimum, maximum, step, soft_range, unit, .. } => {
                let (minimum, maximum) = dragged_range(*minimum, *maximum, *soft_range, start_number);

                unit_token = unit.clone();

                if matches!(current, ShownValue::Whole(_)) {
                    DragRule::WholeSteps { minimum, maximum }
                } else {
                    DragRule::Stepped { step: *step, minimum, maximum }
                }
            }
            PropertyControl::Slider { minimum, maximum, .. } => DragRule::Proportional {
                minimum: *minimum,
                maximum: *maximum,
                width_points: f64::from(target.rect.width),
            },
            PropertyControl::Vector { minimum, maximum, .. } if element.is_some() => {
                DragRule::Stepped { step: VECTOR_ELEMENT_STEP, minimum: *minimum, maximum: *maximum }
            }
            _ => return None,
        };

        Some(Self {
            widget: target.widget,
            field: field.clone(),
            gesture,
            element: *element,
            rule,
            unit_token,
            thresholds: PointerThresholds::default(),
            start_shown: current.clone(),
            start_number,
            current_number: start_number,
            press_point,
            drag_start_x: f64::from(press_point.x),
            waiting_for_threshold: true,
            changed: false,
        })
    }

    pub fn has_changed(&self) -> bool {
        self.changed
    }

    pub fn starting_shown(&self) -> ShownValue {
        self.start_shown.clone()
    }

    fn display_unit(&self) -> DisplayUnit<'_> {
        DisplayUnit::of_token(self.unit_token.as_deref())
    }

    pub fn negated(&self) -> ShownValue {
        replace_shown_number(&self.start_shown, self.element, -self.current_number)
    }

    pub fn move_pointer(&mut self, point: RegionPoint, modifiers: KeyModifiers) -> Option<ShownValue> {
        let x = f64::from(point.x);

        if self.waiting_for_threshold {
            if !self.thresholds.drags_on_either_axis(self.press_point, point) {
                return None;
            }

            self.waiting_for_threshold = false;
            self.drag_start_x = x;
        }

        let snap = SnapStrength::of_modifiers(modifiers);
        let candidate = match self.rule {
            DragRule::Stepped { step, minimum, maximum } => {
                let fine = if modifiers.shift { FINE_NUMBER_FACTOR } else { 1.0 };

                self.drag_stepped(x, step * PRECISION_FLOAT_SCALE * fine, minimum, maximum, snap)
            }
            DragRule::WholeSteps { minimum, maximum } => self.drag_whole(x, minimum, maximum, snap),
            DragRule::Proportional { minimum, maximum, width_points } => {
                self.drag_proportional(x, minimum, maximum, width_points, modifiers)
            }
        };
        if candidate == self.current_number {
            return None;
        }

        self.current_number = candidate;
        self.changed = true;

        Some(replace_shown_number(&self.start_shown, self.element, candidate))
    }

    fn drag_stepped(&mut self, x: f64, rate: f64, minimum: f64, maximum: f64, snap: SnapStrength) -> f64 {
        if rate <= 0.0 {
            return self.current_number;
        }

        let reached = self.start_number + (x - self.drag_start_x) * rate;
        let candidate = snapped_real(reached, minimum, maximum, self.display_unit(), snap);

        self.clamp_moving_start(candidate, rate, minimum, maximum)
    }

    fn drag_whole(&mut self, x: f64, minimum: f64, maximum: f64, snap: SnapStrength) -> f64 {
        let range = maximum - minimum;
        let rate = if range > WIDE_WHOLE_RANGE {
            1.0
        } else if range > MIDDLE_WHOLE_RANGE {
            0.5
        } else {
            1.0 / 16.0
        };

        let reached = (self.start_number + (x - self.drag_start_x) * rate).trunc();
        let candidate = snapped_whole(reached, minimum, maximum, snap);

        self.clamp_moving_start(candidate, rate, minimum, maximum)
    }

    fn clamp_moving_start(&mut self, candidate: f64, rate: f64, minimum: f64, maximum: f64) -> f64 {
        let clamped = candidate.clamp(minimum.min(maximum), maximum.max(minimum));

        if clamped != candidate {
            self.drag_start_x -= (clamped - candidate) / rate;
        }

        clamped
    }

    fn drag_proportional(&self, x: f64, minimum: f64, maximum: f64, width_points: f64, modifiers: KeyModifiers) -> f64 {
        let range = maximum - minimum;
        if width_points <= 0.0 || range == 0.0 {
            return self.current_number;
        }

        let warp = if modifiers.shift { FINE_SLIDER_FACTOR } else { 1.0 };
        let warped_x = self.drag_start_x * (1.0 - warp) + x * warp;
        let start_fraction = (self.start_number - minimum) / range;
        let fraction = ((warped_x - self.drag_start_x) / width_points + start_fraction).clamp(0.0, 1.0);
        let reached = minimum + fraction * range;

        if matches!(self.start_shown, ShownValue::Whole(_)) {
            let rounded = reached.round();

            if modifiers.control && rounded != minimum && rounded != maximum {
                return (rounded / WHOLE_SNAP_STEP).trunc() * WHOLE_SNAP_STEP;
            }

            return rounded;
        }

        if modifiers.control && reached != minimum && reached != maximum {
            return snapped_slider_real(reached, range, modifiers.shift);
        }

        reached
    }
}
