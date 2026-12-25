use std::f32::consts::TAU;

use crate::point_rect::{PointRect, RegionPoint};

pub const WHEEL_CELLS: usize = 28;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HueSaturationValue {
    pub hue: f32,
    pub saturation: f32,
    pub value: f32,
}

pub fn hsv_of_rgb(red: f32, green: f32, blue: f32) -> HueSaturationValue {
    let largest = red.max(green).max(blue);
    let smallest = red.min(green).min(blue);
    let spread = largest - smallest;
    let saturation = if largest > 0.0 { spread / largest } else { 0.0 };

    let hue_sixths = if spread <= 0.0 {
        0.0
    } else if largest == red {
        ((green - blue) / spread).rem_euclid(6.0)
    } else if largest == green {
        (blue - red) / spread + 2.0
    } else {
        (red - green) / spread + 4.0
    };

    HueSaturationValue { hue: hue_sixths / 6.0, saturation, value: largest }
}

pub fn rgb_of_hsv(shown: HueSaturationValue) -> [f32; 3] {
    let hue_sixths = shown.hue.rem_euclid(1.0) * 6.0;
    let chroma = shown.value * shown.saturation;
    let second = chroma * (1.0 - ((hue_sixths % 2.0) - 1.0).abs());
    let floor = shown.value - chroma;

    let (red, green, blue) = match hue_sixths as u32 {
        0 => (chroma, second, 0.0),
        1 => (second, chroma, 0.0),
        2 => (0.0, chroma, second),
        3 => (0.0, second, chroma),
        4 => (second, 0.0, chroma),
        _ => (chroma, 0.0, second),
    };

    [red + floor, green + floor, blue + floor]
}

pub fn hex_of_rgb(rgb: [f32; 3]) -> String {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;

    format!("{:02X}{:02X}{:02X}", byte(rgb[0]), byte(rgb[1]), byte(rgb[2]))
}

pub fn rgb_of_hex(text: &str) -> Option<[f32; 3]> {
    let digits = text.trim().trim_start_matches('#');
    let expanded: String = match digits.len() {
        3 => digits.chars().flat_map(|digit| [digit, digit]).collect(),
        6 => digits.to_owned(),
        _ => return None,
    };
    let packed = u32::from_str_radix(&expanded, 16).ok()?;
    let channel = |shift: u32| ((packed >> shift) & 0xff) as f32 / 255.0;

    Some([channel(16), channel(8), channel(0)])
}

pub fn hue_and_saturation_at(wheel: PointRect, point: RegionPoint) -> (f32, f32) {
    let centre = wheel.centre();
    let radius = wheel.width * 0.5;
    let dx = point.x - centre.x;
    let dy = point.y - centre.y;

    (((-dy).atan2(dx) / TAU).rem_euclid(1.0), (dx.hypot(dy) / radius).min(1.0))
}

pub fn wheel_point_of(wheel: PointRect, shown: HueSaturationValue) -> RegionPoint {
    let centre = wheel.centre();
    let angle = shown.hue * TAU;
    let reach = shown.saturation * wheel.width * 0.5;

    RegionPoint { x: centre.x + reach * angle.cos(), y: centre.y - reach * angle.sin() }
}

pub fn wheel_cells(wheel: PointRect, brightness: f32) -> impl Iterator<Item = (PointRect, [f32; 3])> {
    let side = wheel.width / WHEEL_CELLS as f32;
    let radius = wheel.width * 0.5;

    (0..WHEEL_CELLS * WHEEL_CELLS).filter_map(move |index| {
        let left = wheel.x + (index % WHEEL_CELLS) as f32 * side;
        let top = wheel.y + (index / WHEEL_CELLS) as f32 * side;
        let middle = RegionPoint { x: left + side * 0.5, y: top + side * 0.5 };
        let centre = wheel.centre();
        if (middle.x - centre.x).hypot(middle.y - centre.y) > radius {
            return None;
        }

        let (hue, saturation) = hue_and_saturation_at(wheel, middle);
        let rgb = rgb_of_hsv(HueSaturationValue { hue, saturation, value: brightness });

        Some((PointRect::new(left, top, side + 0.5, side + 0.5), rgb))
    })
}
