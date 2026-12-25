use crate::glyph_atlas::text_measure::TextMeasure;
use melyth_foundation::interface_theme::interface_scale::{InterfaceScaleRoots, reference_scale_roots};

pub const SETTLED_DELAY_SECONDS: f64 = 0.5;
pub const QUICK_DELAY_SECONDS: f64 = 0.2;
pub const REOPENS_WITHIN_SECONDS: f64 = 0.1;
pub const DRAG_THRESHOLD_POINTS: f32 = 3.0;
pub const SPACER_LINE_SHARE: f32 = 0.3;

const POINTER_OFFSET_LINE_SHARE: f32 = 0.2;
const CLAMP_PAD_X_POINTS: f32 = 5.0;
const CLAMP_PAD_Y_POINTS: f32 = 7.0;
const OVERLAP_PAD_LINES: f32 = 5.0;
const POPUP_MARGIN_POINTS: f32 = 12.0;
const NEAR_BOTTOM_SCREEN_SHARE: f32 = 0.25;
const LIFTED_LINES: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipMetrics {
    pub scale_roots: InterfaceScaleRoots,
    pub text_size_points: f32,
    pub line_height_points: f32,
    pub padding_x_span_points: f32,
    pub padding_y_span_points: f32,
    pub spacer_points: f32,
    pub pointer_offset_points: f32,
    pub clamp_pad_x_points: f32,
    pub clamp_pad_y_points: f32,
    pub overlap_pad_points: f32,
    pub popup_margin_points: f32,
    pub lifted_points: f32,
    pub unit_points: f32,
}

pub fn restart_threshold_points() -> f32 {
    DRAG_THRESHOLD_POINTS * reference_scale_roots().ui_scale_factor
}

impl TooltipMetrics {
    pub fn of_atlas(atlas: &TextMeasure, text_size_points: f32) -> Self {
        Self::of_scale_roots(reference_scale_roots(), text_size_points, atlas)
    }

    pub fn of_scale_roots(scale_roots: InterfaceScaleRoots, text_size_points: f32, atlas: &TextMeasure) -> Self {
        let font = atlas.line_metrics(text_size_points);
        let line_height_points =
            (font.ascent_points - font.descent_points + font.line_gap_points).max(text_size_points);
        let ui_scale_factor = scale_roots.ui_scale_factor;
        let pixel_points = f32::from(scale_roots.pixel_size_lines).max(1.0);

        Self {
            scale_roots,
            text_size_points,
            line_height_points,
            padding_x_span_points: line_height_points * scale_roots.tip_padding_x_factor(),
            padding_y_span_points: line_height_points * scale_roots.tip_padding_y_factor(),
            spacer_points: line_height_points * SPACER_LINE_SHARE,
            pointer_offset_points: line_height_points * POINTER_OFFSET_LINE_SHARE,
            clamp_pad_x_points: CLAMP_PAD_X_POINTS * ui_scale_factor,
            clamp_pad_y_points: CLAMP_PAD_Y_POINTS * ui_scale_factor,
            overlap_pad_points: OVERLAP_PAD_LINES * pixel_points,
            popup_margin_points: POPUP_MARGIN_POINTS * ui_scale_factor,
            lifted_points: line_height_points * LIFTED_LINES,
            unit_points: scale_roots.widget_unit_points(),
        }
    }

    pub fn inset_x_points(&self) -> f32 {
        0.5 * self.padding_x_span_points
    }

    pub fn inset_y_points(&self) -> f32 {
        0.5 * self.padding_y_span_points
    }

    pub fn wrap_width_points(&self, window_width_points: f32) -> f32 {
        let roomy = window_width_points - self.padding_x_span_points;

        self.scale_roots.tip_maximum_width_points().min(roomy)
    }

    pub fn is_near_the_bottom(&self, bottom_points: f32, window_height_points: f32) -> bool {
        bottom_points > window_height_points * (1.0 - NEAR_BOTTOM_SCREEN_SHARE)
    }
}
