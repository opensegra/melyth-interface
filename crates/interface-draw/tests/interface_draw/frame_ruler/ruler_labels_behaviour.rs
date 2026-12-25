use melyth_interface_draw::frame_ruler::ruler_labels::{label_text_of_widest_reach, ruler_label_width_points};

const POINTS_PER_CHARACTER: f32 = 6.0;

#[test]
fn the_widest_reach_is_written_with_three_decimals_as_the_reference_measures_it() {
    assert_eq!(label_text_of_widest_reach(-12.25), "12.250");
    assert_eq!(label_text_of_widest_reach(250.0), "250.000");
}

#[test]
fn the_label_width_is_the_wider_reach_plus_six_pixels() {
    let width = ruler_label_width_points(-1.0, 250.0, 2.0, |text| text.len() as f32 * POINTS_PER_CHARACTER);

    assert_eq!(width, 7.0 * POINTS_PER_CHARACTER + 3.0);
}
