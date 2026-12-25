use melyth_foundation::interface_theme::drawn_theme::drawn_theme;
use melyth_interface::app_windows::shell_design::{
    CURSOR_RING_SEGMENTS, CURSOR_RING_UNITS, CURSOR_TICK_INNER_UNITS, CURSOR_TICK_OUTER_UNITS, shell_design_numbers,
};

const TOLERANCE_POINTS: f64 = 1.0e-6;

fn widget_unit_points() -> f64 {
    f64::from(drawn_theme().widget_unit_points)
}

fn matches_points(measured: f64, wanted: f64) -> bool {
    (measured - wanted).abs() < TOLERANCE_POINTS
}

#[test]
fn the_cursor_ring_is_half_a_widget_unit_across_its_radius() {
    let sizes = shell_design_numbers().sizes;
    let unit = widget_unit_points();

    assert!(matches_points(sizes.cursor_ring, CURSOR_RING_UNITS * unit));
    assert!(matches_points(sizes.cursor_ring, 10.0));
}

#[test]
fn the_cursor_crosshair_runs_from_a_quarter_unit_to_a_whole_unit() {
    let sizes = shell_design_numbers().sizes;
    let unit = widget_unit_points();

    assert!(matches_points(sizes.cursor_tick_inner, CURSOR_TICK_INNER_UNITS * unit));
    assert!(matches_points(sizes.cursor_tick_outer, CURSOR_TICK_OUTER_UNITS * unit));
    assert!(matches_points(sizes.cursor_tick_inner, 5.0));
    assert!(matches_points(sizes.cursor_tick_outer, 20.0));
}

#[test]
fn the_cursor_ring_dash_is_one_of_twelve_segments_of_its_circumference() {
    let sizes = shell_design_numbers().sizes;
    let circumference = 2.0 * std::f64::consts::PI * sizes.cursor_ring;

    assert!(matches_points(sizes.cursor_dash, circumference / CURSOR_RING_SEGMENTS));
    assert!(matches_points(sizes.cursor_dash, 5.235_987_755_982_988));
}

#[test]
fn every_cursor_size_scales_with_the_widget_unit() {
    let sizes = shell_design_numbers().sizes;
    let unit = widget_unit_points();

    assert!(matches_points(sizes.cursor_tick_outer / unit, CURSOR_TICK_OUTER_UNITS));
    assert!(matches_points(sizes.cursor_ring / unit, CURSOR_RING_UNITS));
    assert!(matches_points(sizes.cursor_tick_inner / unit, CURSOR_TICK_INNER_UNITS));
}
