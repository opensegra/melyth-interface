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
