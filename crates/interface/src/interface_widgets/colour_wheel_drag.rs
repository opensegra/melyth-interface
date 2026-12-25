use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::hue_saturation_value::{HueSaturationValue, hsv_of_rgb, hue_and_saturation_at, rgb_of_hsv};
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::fields::panel_field::PanelField;
use crate::hit_path::hit_list::{HitAction, HitTarget};

pub const WHEEL_ELEMENT: u8 = 0;
pub const BRIGHTNESS_ELEMENT: u8 = 1;
const COLOUR_CHANNELS: usize = 3;
const DARKEST_CHOSEN_BRIGHTNESS: f32 = 0.0001;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WheelPart {
    HueAndSaturation,
    Brightness,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColourWheelDrag {
    pub field: PanelField,
    pub gesture: u64,
    part: WheelPart,
    rect: PointRect,
    start_channels: Vec<f64>,
    shown: HueSaturationValue,
    changed: bool,
}

impl ColourWheelDrag {
    pub fn begin(target: &HitTarget, gesture: u64) -> Option<Self> {
        let HitAction::SetProperty { field, control: PropertyControl::ColourWheel, current, element } = &target.action
        else {
            return None;
        };
        let ShownValue::Reals(channels) = current else { return None };
        let [red, green, blue, ..] = channels.as_slice() else { return None };

        let part = match element {
            Some(WHEEL_ELEMENT) => WheelPart::HueAndSaturation,
            Some(BRIGHTNESS_ELEMENT) => WheelPart::Brightness,
            _ => return None,
        };

        Some(Self {
            field: field.clone(),
            gesture,
            part,
            rect: target.rect,
            shown: hsv_of_rgb(*red as f32, *green as f32, *blue as f32),
            start_channels: channels.clone(),
            changed: false,
        })
    }

    pub fn move_pointer(&mut self, point: RegionPoint) -> Option<ShownValue> {
        let before = self.shown;

        match self.part {
            WheelPart::HueAndSaturation => {
                (self.shown.hue, self.shown.saturation) = hue_and_saturation_at(self.rect, point);
                self.shown.value = self.shown.value.max(DARKEST_CHOSEN_BRIGHTNESS);
            }
            WheelPart::Brightness => {
                self.shown.value = (1.0 - (point.y - self.rect.y) / self.rect.height).clamp(0.0, 1.0);
            }
        }

        if self.shown == before {
            return None;
        }

        self.changed = true;

        let rgb = rgb_of_hsv(self.shown).map(f64::from);

        Some(ShownValue::Reals(
            rgb.into_iter().chain(self.start_channels.iter().skip(COLOUR_CHANNELS).copied()).collect(),
        ))
    }

    pub fn starting_shown(&self) -> Option<ShownValue> {
        self.changed.then(|| ShownValue::Reals(self.start_channels.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hit_path::hit_list::{WidgetId, WidgetKind};

    fn target(channels: &[f64], element: u8) -> HitTarget {
        HitTarget {
            rect: PointRect::new(0.0, 0.0, 100.0, 100.0),
            widget: WidgetId(1),
            kind: WidgetKind::Slider,
            control_id: "brush.color".to_owned(),
            tooltip: None,
            label: None,
            drawn_text: String::new(),
            action: HitAction::SetProperty {
                field: PanelField::of("brush.color".to_owned()),
                control: PropertyControl::ColourWheel,
                current: ShownValue::Reals(channels.to_vec()),
                element: Some(element),
            },
            enabled: true,
        }
    }

    fn dragged(channels: &[f64], element: u8, x: f32, y: f32) -> Vec<f64> {
        let mut drag = ColourWheelDrag::begin(&target(channels, element), 1)
            .unwrap_or_else(|| panic!("the wheel takes the press"));

        match drag.move_pointer(RegionPoint { x, y }) {
            Some(ShownValue::Reals(reals)) => reals,
            other => panic!("a colour, not {other:?}"),
        }
    }

    #[test]
    fn the_wheel_sets_hue_and_saturation_and_keeps_brightness_and_alpha() {
        let reals = dragged(&[0.5, 0.5, 0.5, 0.25], WHEEL_ELEMENT, 100.0, 50.0);

        assert_eq!(reals.len(), 4);
        assert!((reals[0] - 0.5).abs() < 1e-6);
        assert!(reals[1].abs() < 1e-6 && reals[2].abs() < 1e-6);
        assert_eq!(reals[3], 0.25);
    }

    #[test]
    fn the_slider_sets_brightness_and_the_drag_keeps_the_hue_through_black() {
        let mut drag = ColourWheelDrag::begin(&target(&[1.0, 0.0, 0.0], BRIGHTNESS_ELEMENT), 1)
            .unwrap_or_else(|| panic!("the slider takes the press"));

        assert_eq!(drag.move_pointer(RegionPoint { x: 5.0, y: 100.0 }), Some(ShownValue::Reals(vec![0.0; 3])));
        assert_eq!(drag.move_pointer(RegionPoint { x: 5.0, y: 50.0 }), Some(ShownValue::Reals(vec![0.5, 0.0, 0.0])));
        assert_eq!(drag.starting_shown(), Some(ShownValue::Reals(vec![1.0, 0.0, 0.0])));
    }

    #[test]
    fn a_colour_without_a_value_takes_no_drag() {
        let mut unread = target(&[], WHEEL_ELEMENT);

        assert!(ColourWheelDrag::begin(&unread, 1).is_none());

        unread.kind = WidgetKind::Number;
        assert!(ColourWheelDrag::begin(&unread, 1).is_none());
    }
}
