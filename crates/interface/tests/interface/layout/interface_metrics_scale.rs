use melyth_foundation::interface_theme::interface_scale::InterfaceScaleRoots;
use melyth_interface::layout::interface_metrics::{InterfaceMetrics, SeparatorPlacement};

const TOLERANCE_POINTS: f32 = 1e-4;
const TEXT_SIZE_POINTS: f32 = 11.0;

fn metrics_at_dpi(dpi: f32) -> InterfaceMetrics {
    InterfaceMetrics::from_scale_roots(InterfaceScaleRoots::from_dpi(dpi, 0), TEXT_SIZE_POINTS)
}

fn assert_drawn(metric: &str, drawn: f32, expected: f32) {
    let drift = (drawn - expected).abs();

    assert!(drift <= TOLERANCE_POINTS, "{metric} draws {drawn} against the reference's {expected}, a drift of {drift}");
}

fn assert_every_metric(metrics: &InterfaceMetrics, expected: [f32; 23]) {
    assert_drawn("unit", metrics.unit, expected[0]);
    assert_drawn("text_size", metrics.text_size, expected[1]);
    assert_drawn("panel_margin_x", metrics.panel_margin_x, expected[2]);
    assert_drawn("panel_margin_y", metrics.panel_margin_y, expected[3]);
    assert_drawn("panel_header", metrics.panel_header, expected[4]);
    assert_drawn("panel_space", metrics.panel_space, expected[5]);
    assert_drawn("panelouter", metrics.panelouter, expected[6]);
    assert_drawn("panel_radius", metrics.panel_radius, expected[7]);
    assert_drawn("sub_panel_padding", metrics.sub_panel_padding, expected[8]);
    assert_drawn("sub_panel_indent", metrics.sub_panel_indent, expected[9]);
    assert_drawn("template_space", metrics.template_space, expected[10]);
    assert_drawn("column_space", metrics.column_space, expected[11]);
    assert_drawn("box_space", metrics.box_space, expected[12]);
    assert_drawn("button_space_x", metrics.button_space_x, expected[13]);
    assert_drawn("button_space_y", metrics.button_space_y, expected[14]);
    assert_drawn("separator", metrics.separator, expected[15]);
    assert_drawn("separator_menu", metrics.separator_menu, expected[16]);
    assert_drawn("text_padding", metrics.text_padding, expected[17]);
    assert_drawn("icon_size", metrics.icon_size, expected[18]);
    assert_drawn("pixel", metrics.pixel, expected[19]);
    assert_drawn("split_factor", metrics.split_factor, expected[20]);
    assert_drawn("number_padding_factor", metrics.number_padding_factor, expected[21]);
    assert_drawn("fixed_button_width", metrics.fixed_button_width, expected[22]);
}

#[test]
fn every_metric_at_the_factory_default_draws_what_it_drew_before_the_roots_were_inverted() {
    let metrics = metrics_at_dpi(72.0);
    let before = [
        20.0, 11.0, 8.0, 2.0, 25.0, 8.0, 4.0, 4.0, 2.0, 14.0, 5.0, 8.0, 5.0, 8.0, 2.0, 6.0, 7.0, 8.0, 16.0, 1.0, 0.4,
        0.425, 200.0,
    ];

    assert_every_metric(&metrics, before);
    assert_eq!(metrics.scale_roots.ui_scale_factor, 1.0);
    assert_eq!(metrics.scale_roots.pixel_size_lines, 1);
}

#[test]
fn every_metric_on_a_double_scale_display_draws_what_it_drew_before_as_well() {
    let metrics = metrics_at_dpi(144.0);
    let before = [
        40.0, 11.0, 16.0, 4.0, 50.0, 16.0, 8.0, 8.0, 4.0, 28.0, 10.0, 16.0, 10.0, 16.0, 4.0, 12.0, 14.0, 16.0, 32.0,
        2.0, 0.4, 0.425, 400.0,
    ];

    assert_every_metric(&metrics, before);
    assert_eq!(metrics.scale_roots.pixel_size_lines, 2);
}

#[test]
fn a_one_and_a_half_times_display_draws_the_reference_s_numbers_rather_than_the_reconstructed_ones() {
    let metrics = metrics_at_dpi(108.0);
    let reference = [
        29.0, 11.0, 11.6, 2.9, 36.25, 12.0, 6.0, 5.8, 2.9, 20.3, 7.0, 12.0, 7.0, 12.0, 3.0, 9.0, 10.0, 12.0, 24.0, 1.0,
        0.4, 0.425, 290.0,
    ];

    assert_every_metric(&metrics, reference);
}

#[test]
fn a_one_and_three_quarter_times_display_draws_the_reference_s_numbers_too() {
    let metrics = metrics_at_dpi(126.0);

    assert_drawn("unit", metrics.unit, 34.0);
    assert_drawn("panel_space", metrics.panel_space, 14.0);
    assert_drawn("button_space_y", metrics.button_space_y, 3.0);
    assert_drawn("icon_size", metrics.icon_size, 28.0);
    assert_drawn("separator", metrics.separator, 10.0);
    assert_drawn("pixel", metrics.pixel, 1.0);
}

#[test]
fn the_pixel_size_the_metrics_draw_with_is_a_whole_number_of_lines() {
    for dpi in [48.0, 60.0, 72.0, 90.0, 108.0, 126.0, 144.0] {
        let metrics = metrics_at_dpi(dpi);

        assert_eq!(metrics.pixel, metrics.pixel.trunc(), "{dpi} dpi draws a pixel size of {} points", metrics.pixel);
        assert!(metrics.pixel >= 1.0, "{dpi} dpi never draws a pixel size below one line");
    }
}

#[test]
fn a_menu_separator_is_the_reference_s_seven_points_where_a_panel_s_is_six() {
    let metrics = metrics_at_dpi(72.0);

    assert_drawn("panel separator", metrics.separator_points(SeparatorPlacement::Panel, 1.0), 6.0);
    assert_drawn("menu separator", metrics.separator_points(SeparatorPlacement::Menu, 1.0), 7.0);
    assert_drawn("panel separator at twice the factor", metrics.separator_points(SeparatorPlacement::Panel, 2.0), 12.0);
    assert_drawn("menu separator at twice the factor", metrics.separator_points(SeparatorPlacement::Menu, 2.0), 14.0);
    assert_drawn("menu separator at half the factor", metrics.separator_points(SeparatorPlacement::Menu, 0.5), 3.0);
}

#[test]
fn the_outer_panel_margin_the_reference_has_and_we_lacked_is_four_points() {
    assert_drawn("panelouter", metrics_at_dpi(72.0).panelouter, 4.0);
    assert_drawn("panelouter", metrics_at_dpi(144.0).panelouter, 8.0);
}
