use melyth_foundation::interface_theme::interface_scale::{InterfaceScaleRoots, reference_scale_roots};
use melyth_foundation::interface_theme::reference_metric_factors::measured_unit_factor;

const BLOCK_MARGIN_UNIT_FACTOR: f32 = 0.5;
const ROW_SPACE_Y_METRIC: &str = "button_space_y";
const ROW_SPACE_X_METRIC: &str = "button_space_x";
const SEPARATOR_METRIC: &str = "separator";
const SPLIT_METRIC: &str = "split_factor";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopupBlockMetrics {
    pub unit_points: f32,
    pub block_margin_points: f32,
    pub row_points: f32,
    pub row_gap_points: f32,
    pub button_gap_points: f32,
    pub separator_points: f32,
    pub label_share: f32,
}

impl PopupBlockMetrics {
    pub fn of_scale_roots(scale_roots: InterfaceScaleRoots) -> Self {
        let unit_points = scale_roots.widget_unit_points();
        let ui_scale_factor = scale_roots.ui_scale_factor;

        Self {
            unit_points,
            block_margin_points: unit_points * BLOCK_MARGIN_UNIT_FACTOR,
            row_points: unit_points,
            row_gap_points: scaled_whole_points_of(ROW_SPACE_Y_METRIC, ui_scale_factor),
            button_gap_points: scaled_whole_points_of(ROW_SPACE_X_METRIC, ui_scale_factor),
            separator_points: scaled_whole_points_of(SEPARATOR_METRIC, ui_scale_factor),
            label_share: measured_unit_factor(SPLIT_METRIC),
        }
    }
}

impl Default for PopupBlockMetrics {
    fn default() -> Self {
        Self::of_scale_roots(reference_scale_roots())
    }
}

pub fn popup_block_metrics() -> PopupBlockMetrics {
    PopupBlockMetrics::default()
}

fn scaled_whole_points_of(metric: &str, ui_scale_factor: f32) -> f32 {
    let unscaled = (measured_unit_factor(metric) * reference_scale_roots().widget_unit_points()).round();

    (unscaled * ui_scale_factor).floor()
}
