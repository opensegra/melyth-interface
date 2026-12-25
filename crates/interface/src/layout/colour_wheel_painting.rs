use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::draw_list::RoundedCorners;
use melyth_interface_draw::hue_saturation_value::{
    HueSaturationValue, hsv_of_rgb, rgb_of_hsv, wheel_cells, wheel_point_of,
};
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::PointRect;

use crate::hit_path::hit_list::{HitAction, WidgetKind};
use crate::interface_widgets::colour_wheel_drag::{BRIGHTNESS_ELEMENT, WHEEL_ELEMENT};
use crate::layout::layout_colours::TRANSPARENT;
use crate::layout::layout_pass::{BoxPaint, HitSpec, LayoutPass};
use crate::layout::property_widgets::{DISABLED_COLOUR_ALPHA_FACTOR, PropertyNode};
use crate::layout::widget_identity::widget_id_of_element;

pub const COLOUR_WHEEL_UNITS: f32 = 5.0;
const BRIGHTNESS_WIDTH_POINTS: f32 = 14.0;
const BRIGHTNESS_GAP_POINTS: f32 = 6.0;
const MARKER_POINTS: f32 = 8.0;
const MARKER_LINE_POINTS: f32 = 2.0;
const MARKER_COLOUR: Rgba = Rgba { red: 1.0, green: 1.0, blue: 1.0, alpha: 1.0 };
const WHEEL_TOOLTIP: &str = "Hue and Saturation";
const BRIGHTNESS_TOOLTIP: &str = "Value";

struct WheelPlaces {
    wheel: PointRect,
    brightness: PointRect,
}

fn wheel_places(rect: PointRect, scale: f32) -> WheelPlaces {
    let slider_width = BRIGHTNESS_WIDTH_POINTS * scale;
    let gap = BRIGHTNESS_GAP_POINTS * scale;
    let room = (rect.width - slider_width - gap).max(0.0);
    let diameter = room.min(rect.height);
    let left = rect.x + (room - diameter) * 0.5;
    let top = rect.y + (rect.height - diameter) * 0.5;

    WheelPlaces {
        wheel: PointRect::new(left, top, diameter, diameter),
        brightness: PointRect::new(rect.max_x() - slider_width, rect.y, slider_width, rect.height),
    }
}

impl LayoutPass<'_> {
    pub fn paint_colour_wheel(&mut self, property: &PropertyNode<'_>, shown: &ShownValue, rect: PointRect) {
        let channels = match shown {
            ShownValue::Reals(channels) => channels.as_slice(),
            _ => &[],
        };
        let channel = |index: usize| channels.get(index).copied().unwrap_or(0.0) as f32;
        let colour = hsv_of_rgb(channel(0), channel(1), channel(2));
        let places = wheel_places(rect, self.metrics.scale_roots.ui_scale_factor);
        let alpha = if property.enabled && !self.inactive { 1.0 } else { DISABLED_COLOUR_ALPHA_FACTOR };

        self.paint_wheel_disc(places.wheel, colour, alpha);
        self.paint_brightness_slider(places.brightness, colour, alpha);
        self.push_wheel_hit(property, shown, places.wheel, WHEEL_ELEMENT);
        self.push_wheel_hit(property, shown, places.brightness, BRIGHTNESS_ELEMENT);
    }

    fn paint_wheel_disc(&mut self, wheel: PointRect, colour: HueSaturationValue, alpha: f32) {
        if self.is_hidden(wheel) {
            return;
        }

        for (cell, [red, green, blue]) in wheel_cells(wheel, colour.value.clamp(0.0, 1.0)) {
            self.push_flat_box(cell, 0.0, RoundedCorners::NONE, Rgba::new(red, green, blue, alpha));
        }

        let chosen = wheel_point_of(wheel, colour);
        let side = MARKER_POINTS * self.metrics.scale_roots.ui_scale_factor;

        self.push_round_box(BoxPaint {
            rect: PointRect::new(chosen.x - side * 0.5, chosen.y - side * 0.5, side, side),
            radius: side * 0.5,
            corners: RoundedCorners::ALL,
            fill_top: TRANSPARENT,
            fill_bottom: TRANSPARENT,
            outline: MARKER_COLOUR,
            emboss: None,
        });
    }

    fn paint_brightness_slider(&mut self, slider: PointRect, colour: HueSaturationValue, alpha: f32) {
        let [red, green, blue] = rgb_of_hsv(HueSaturationValue { value: 1.0, ..colour });
        let thickness = MARKER_LINE_POINTS * self.metrics.scale_roots.ui_scale_factor;
        let reach = slider.y + (1.0 - colour.value.clamp(0.0, 1.0)) * (slider.height - thickness);

        self.push_round_box(BoxPaint {
            rect: slider,
            radius: self.theme.regular.roundness * self.metrics.unit,
            corners: RoundedCorners::ALL,
            fill_top: Rgba::new(red, green, blue, alpha),
            fill_bottom: Rgba::new(0.0, 0.0, 0.0, alpha),
            outline: self.theme.regular.outline,
            emboss: None,
        });
        self.push_flat_box(
            PointRect::new(slider.x, reach, slider.width, thickness),
            0.0,
            RoundedCorners::NONE,
            MARKER_COLOUR,
        );
    }

    fn push_wheel_hit(&mut self, property: &PropertyNode<'_>, shown: &ShownValue, rect: PointRect, element: u8) {
        self.push_hit(HitSpec {
            rect,
            widget: widget_id_of_element(property.path, element),
            kind: WidgetKind::Slider,
            control_id: property.path,
            tooltip: if element == WHEEL_ELEMENT { WHEEL_TOOLTIP } else { BRIGHTNESS_TOOLTIP },
            action: HitAction::SetProperty {
                field: property.field.clone(),
                control: PropertyControl::ColourWheel,
                current: shown.clone(),
                element: Some(element),
            },
            enabled: property.enabled,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_stays_round_and_the_slider_keeps_the_right_edge() {
        let wide = wheel_places(PointRect::new(10.0, 0.0, 200.0, 100.0), 1.0);
        let narrow = wheel_places(PointRect::new(0.0, 0.0, 60.0, 100.0), 1.0);

        assert_eq!(wide.wheel, PointRect::new(50.0, 0.0, 100.0, 100.0));
        assert_eq!(wide.brightness, PointRect::new(196.0, 0.0, 14.0, 100.0));
        assert_eq!(narrow.wheel, PointRect::new(0.0, 30.0, 40.0, 40.0));
    }
}
