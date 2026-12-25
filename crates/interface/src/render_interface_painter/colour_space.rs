use melyth_foundation::interface_draw_list::rgba::Rgba;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetColourSpace {
    EncodedByTarget,
    WrittenAsGiven,
}

impl TargetColourSpace {
    pub fn for_format(format: wgpu::TextureFormat) -> Self {
        if format.is_srgb() {
            return Self::EncodedByTarget;
        }

        Self::WrittenAsGiven
    }

    pub fn shader_colour(self, colour: Rgba) -> [f32; 4] {
        match self {
            Self::EncodedByTarget => [
                linear_from_srgb(colour.red),
                linear_from_srgb(colour.green),
                linear_from_srgb(colour.blue),
                colour.alpha,
            ],
            Self::WrittenAsGiven => [colour.red, colour.green, colour.blue, colour.alpha],
        }
    }

    pub fn clear_colour(self, colour: Rgba) -> wgpu::Color {
        let [red, green, blue, alpha] = self.shader_colour(colour);

        wgpu::Color { r: f64::from(red), g: f64::from(green), b: f64::from(blue), a: f64::from(alpha) }
    }
}

pub fn linear_from_srgb(encoded: f32) -> f32 {
    if encoded <= 0.04045 {
        return encoded / 12.92;
    }

    ((encoded + 0.055) / 1.055).powf(2.4)
}
