use melyth_action_values::mask::data_block::{MaskDisplayType, MaskOverlayMode};
use melyth_engine_session::mask_drawing::MaskDrawing;

use crate::mask_overlay::mask_overlay_picture::MaskOverlayPicture;

pub const DEFAULT_BLEND_FACTOR: f32 = 0.7;

pub const MASK_DISPLAY_CHOICES: [(&str, &str, MaskDisplayType); 4] = [
    ("OUTLINE", "Outline", MaskDisplayType::Outline),
    ("DASH", "Dash", MaskDisplayType::Dash),
    ("BLACK", "Black", MaskDisplayType::Black),
    ("WHITE", "White", MaskDisplayType::White),
];

pub const MASK_OVERLAY_CHOICES: [(&str, &str, MaskOverlayMode); 2] = [
    ("ALPHA_CHANNEL", "Alpha Channel", MaskOverlayMode::AlphaChannel),
    ("COMBINED", "Combined", MaskOverlayMode::Combined),
];

#[derive(Clone, Debug, PartialEq)]
pub struct MaskCanvasShown {
    pub drawing: MaskDrawing,
    pub display_type: MaskDisplayType,
    pub shows_spline: bool,
    pub shows_overlay: bool,
    pub overlay_mode: MaskOverlayMode,
    pub blend_factor: f32,
    pub overlay: Option<MaskOverlayPicture>,
    pub selection_median: Option<[f32; 2]>,
    pub selection_middle: Option<[f32; 2]>,
}

impl Default for MaskCanvasShown {
    fn default() -> Self {
        Self {
            drawing: MaskDrawing::default(),
            display_type: MaskDisplayType::Outline,
            shows_spline: true,
            shows_overlay: false,
            overlay_mode: MaskOverlayMode::AlphaChannel,
            blend_factor: DEFAULT_BLEND_FACTOR,
            overlay: None,
            selection_median: None,
            selection_middle: None,
        }
    }
}

impl MaskCanvasShown {
    pub fn display_identifier(&self) -> &'static str {
        MASK_DISPLAY_CHOICES
            .iter()
            .find(|(_, _, display)| *display == self.display_type)
            .map_or(MASK_DISPLAY_CHOICES[0].0, |(identifier, _, _)| *identifier)
    }

    pub fn overlay_identifier(&self) -> &'static str {
        MASK_OVERLAY_CHOICES
            .iter()
            .find(|(_, _, mode)| *mode == self.overlay_mode)
            .map_or(MASK_OVERLAY_CHOICES[0].0, |(identifier, _, _)| *identifier)
    }

    pub fn overlay_opacity(&self) -> f32 {
        match self.overlay_mode {
            MaskOverlayMode::AlphaChannel => 1.0,
            MaskOverlayMode::Combined => self.blend_factor.clamp(0.0, 1.0),
        }
    }
}
