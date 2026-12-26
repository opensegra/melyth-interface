use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_foundation::interface_theme::drawn_values::DrawnNumber;
use melyth_foundation::interface_theme::interface_scale::{InterfaceScaleRoots, reference_scale_roots};
use melyth_foundation::interface_theme::reference_metric_factors::measured_unit_factor;

static PANEL_ROUNDNESS: DrawnNumber = DrawnNumber::new("user_interface.panel_roundness", 0.4);
const PANEL_RADIUS_UNITS: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeparatorPlacement {
    Panel,
    Menu,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InterfaceMetrics {
    pub scale_roots: InterfaceScaleRoots,
    pub unit: f32,
    pub text_size: f32,
    pub panel_margin_x: f32,
    pub panel_margin_y: f32,
    pub panel_header: f32,
    pub panel_space: f32,
    pub panelouter: f32,
    pub panel_radius: f32,
    pub sub_panel_padding: f32,
    pub sub_panel_indent: f32,
    pub template_space: f32,
    pub column_space: f32,
    pub box_space: f32,
    pub button_space_x: f32,
    pub button_space_y: f32,
    pub separator: f32,
    pub separator_menu: f32,
    pub text_padding: f32,
    pub icon_size: f32,
    pub pixel: f32,
    pub split_factor: f32,
    pub number_padding_factor: f32,
    pub fixed_button_width: f32,
    pub screen_margin: f32,
    pub popup_top_margin: f32,
    pub tip_padding_x: f32,
    pub tip_padding_y: f32,
    pub tip_maximum_width: f32,
}

impl SeparatorPlacement {
    fn measured_metric(self) -> &'static str {
        match self {
            Self::Panel => "separator",
            Self::Menu => "separator_menu",
        }
    }
}

impl InterfaceMetrics {
    pub fn from_theme(theme: &InterfaceTheme) -> Self {
        Self::from_scale_roots(reference_scale_roots(), theme.text_size_points)
    }

    pub fn from_scale_roots(scale_roots: InterfaceScaleRoots, text_size_points: f32) -> Self {
        let ui_scale_factor = scale_roots.ui_scale_factor;
        let unit_points = scale_roots.widget_unit_points();

        Self {
            scale_roots,
            unit: unit_points,
            text_size: text_size_points,
            panel_margin_x: unit_points_of("panel_margin_x", unit_points),
            panel_margin_y: unit_points_of("panel_margin_y", unit_points),
            panel_header: unit_points_of("panel_header", unit_points),
            panel_space: truncated_points_of("panel_space", ui_scale_factor),
            panelouter: truncated_points_of("panelouter", ui_scale_factor),
            panel_radius: PANEL_ROUNDNESS.drawn() * PANEL_RADIUS_UNITS * unit_points,
            sub_panel_padding: unit_points_of("sub_panel_padding", unit_points),
            sub_panel_indent: unit_points_of("sub_panel_indent", unit_points),
            template_space: truncated_points_of("template_space", ui_scale_factor),
            column_space: truncated_points_of("column_space", ui_scale_factor),
            box_space: truncated_points_of("box_space", ui_scale_factor),
            button_space_x: truncated_points_of("button_space_x", ui_scale_factor),
            button_space_y: truncated_points_of("button_space_y", ui_scale_factor),
            separator: truncated_points_of("separator", ui_scale_factor),
            separator_menu: truncated_points_of("separator_menu", ui_scale_factor),
            text_padding: unit_points_of("text_padding", unit_points).round(),
            icon_size: scaled_points_of("icon_size", ui_scale_factor),
            pixel: f32::from(scale_roots.pixel_size_lines),
            split_factor: unit_factor_of("split_factor"),
            number_padding_factor: unit_factor_of("number_padding_factor"),
            fixed_button_width: unit_points_of("fixed_button_width", unit_points),
            screen_margin: scale_roots.screen_margin_points(),
            popup_top_margin: scale_roots.popup_top_margin_points(),
            tip_padding_x: scale_roots.tip_padding_x_factor(),
            tip_padding_y: scale_roots.tip_padding_y_factor(),
            tip_maximum_width: scale_roots.tip_maximum_width_points(),
        }
    }

    pub fn separator_points(&self, placement: SeparatorPlacement, factor: f32) -> f32 {
        let unscaled_points = unscaled_whole_points_of(placement.measured_metric());

        (unscaled_points * self.scale_roots.ui_scale_factor * factor).floor()
    }
}

fn unit_factor_of(metric: &str) -> f32 {
    measured_unit_factor(metric)
}

fn unit_points_of(metric: &str, unit_points: f32) -> f32 {
    unit_factor_of(metric) * unit_points
}

fn unscaled_points_of(metric: &str) -> f32 {
    unit_factor_of(metric) * reference_scale_roots().widget_unit_points()
}

fn unscaled_whole_points_of(metric: &str) -> f32 {
    unscaled_points_of(metric).round()
}

fn scaled_points_of(metric: &str, ui_scale_factor: f32) -> f32 {
    unscaled_whole_points_of(metric) * ui_scale_factor
}

fn truncated_points_of(metric: &str, ui_scale_factor: f32) -> f32 {
    scaled_points_of(metric, ui_scale_factor).floor()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEASURED_METRICS: [&str; 24] = [
        "fixed_button_width",
        "screen_margin",
        "popup_top_margin",
        "tip_padding_x",
        "tip_padding_y",
        "tip_maximum_width",
        "panel_margin_x",
        "panel_margin_y",
        "panel_header",
        "panel_space",
        "panelouter",
        "sub_panel_padding",
        "sub_panel_indent",
        "template_space",
        "column_space",
        "box_space",
        "button_space_x",
        "button_space_y",
        "separator",
        "separator_menu",
        "text_padding",
        "icon_size",
        "split_factor",
        "number_padding_factor",
    ];

    #[test]
    fn every_factor_the_metrics_read_is_in_the_loaded_table() {
        for metric in MEASURED_METRICS {
            let factor = unit_factor_of(metric);

            assert!(factor.is_finite() && factor > 0.0, "{metric} reads a factor of {factor} from the loaded table");
        }
    }
}
