const LABEL_PADDING_PIXELS: f32 = 6.0;

pub fn label_text_of_widest_reach(frame: f32) -> String {
    format!("{:.3}", frame.abs())
}

pub fn ruler_label_width_points(
    first_frame: f32,
    last_frame: f32,
    pixels_per_point: f32,
    mut measure_points: impl FnMut(&str) -> f32,
) -> f32 {
    let first_width = measure_points(&label_text_of_widest_reach(first_frame));
    let last_width = measure_points(&label_text_of_widest_reach(last_frame));

    first_width.max(last_width) + LABEL_PADDING_PIXELS / pixels_per_point.max(f32::MIN_POSITIVE)
}
