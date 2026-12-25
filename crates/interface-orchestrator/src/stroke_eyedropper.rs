use melyth_action_values::grease_pencil::material_style::{GreasePencilEyedropperMode, SampledMaterialColors};
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_foundation::raster::srgb_to_linear;

use crate::ffi_view::view::view_core::CapturedFrame;

const RGBA_BYTES: usize = 4;
const P3_TO_SRGB: [[f32; 3]; 3] =
    [[1.224_94, -0.224_94, 0.0], [-0.042_057, 1.042_057, 0.0], [-0.019_638, -0.078_636, 1.098_274]];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StrokeEyedropper {
    sum: [f32; 3],
    samples: u32,
}

pub fn linear_color_of(display: [f32; 3]) -> [f32; 3] {
    display.map(srgb_to_linear)
}

pub fn frame_color_at(frame: &CapturedFrame, (x, y): (f32, f32)) -> Option<[f32; 3]> {
    if x < 0.0 || y < 0.0 || x >= frame.width as f32 || y >= frame.height as f32 {
        return None;
    }

    let start = (y as usize * frame.width as usize + x as usize) * RGBA_BYTES;
    let texel = frame.pixels.get(start..start + RGBA_BYTES)?;
    let linear = linear_color_of([texel[0], texel[1], texel[2]].map(|byte| f32::from(byte) / 255.0));

    if !frame.display_p3 {
        return Some(linear);
    }

    Some(P3_TO_SRGB.map(|row| {
        let mixed: f32 = row.iter().zip(&linear).map(|(share, channel)| share * channel).sum();

        mixed.clamp(0.0, 1.0)
    }))
}

pub fn sampled_colors_for(control: bool, shift: bool) -> SampledMaterialColors {
    match (control, shift) {
        (true, true) => SampledMaterialColors::Both,
        (false, true) => SampledMaterialColors::Fill,
        _ => SampledMaterialColors::Stroke,
    }
}

impl StrokeEyedropper {
    pub fn sample(&mut self, linear: [f32; 3]) {
        for (total, channel) in self.sum.iter_mut().zip(linear) {
            *total += channel;
        }

        self.samples += 1;
    }

    pub fn color(&self) -> Option<[f32; 3]> {
        (self.samples > 0).then(|| self.sum.map(|total| total / self.samples as f32))
    }

    pub fn action(&self, material_mode: SampledMaterialColors) -> Option<Action> {
        Some(Action::Interface(InterfaceAction::GreasePencilEyedropper {
            color: self.color()?,
            mode: GreasePencilEyedropperMode::Material,
            material_mode,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(display_p3: bool) -> CapturedFrame {
        let pixels = vec![255, 0, 0, 255, 255, 255, 255, 255];

        CapturedFrame { width: 2, height: 1, pixels, display_p3 }
    }

    #[test]
    fn a_drag_gives_the_mean_of_the_colors_it_crossed() {
        let mut eyedropper = StrokeEyedropper::default();

        assert!(eyedropper.action(SampledMaterialColors::Fill).is_none(), "nothing was sampled");

        eyedropper.sample([1.0, 0.0, 0.5]);
        eyedropper.sample([0.0, 0.0, 0.5]);

        assert_eq!(eyedropper.color(), Some([0.5, 0.0, 0.5]));
        assert!(matches!(
            eyedropper.action(SampledMaterialColors::Fill),
            Some(Action::Interface(InterfaceAction::GreasePencilEyedropper {
                material_mode: SampledMaterialColors::Fill,
                mode: GreasePencilEyedropperMode::Material,
                ..
            }))
        ));
    }

    #[test]
    fn a_pixel_of_the_view_is_read_in_linear_srgb() {
        assert_eq!(frame_color_at(&frame(false), (0.5, 0.5)), Some([1.0, 0.0, 0.0]));
        assert_eq!(frame_color_at(&frame(false), (2.0, 0.0)), None);

        let white = frame_color_at(&frame(true), (1.0, 0.0)).unwrap_or_else(|| panic!("a pixel in the frame"));

        assert!(white.iter().all(|channel| (channel - 1.0).abs() < 1e-3), "white stays white: {white:?}");
    }

    #[test]
    fn control_and_shift_choose_the_stroke_the_fill_or_both() {
        assert_eq!(sampled_colors_for(false, false), SampledMaterialColors::Stroke);
        assert_eq!(sampled_colors_for(true, false), SampledMaterialColors::Stroke);
        assert_eq!(sampled_colors_for(false, true), SampledMaterialColors::Fill);
        assert_eq!(sampled_colors_for(true, true), SampledMaterialColors::Both);
    }
}
