const LABEL_PADDING_PIXELS: f32 = 6.0;

pub fn label_text_of_widest_reach(frame: f32) -> String {
    format!("{:.3}", frame.abs())
}

pub fn ruler_label_width_points(
    first_frame: f32,
    last_frame: f32,
    pixels_per_point: f32,
    measure_points: impl FnMut(&str) -> f32,
) -> f32 {
    let labels = [first_frame, last_frame].map(label_text_of_widest_reach);

    widest_label_points(&labels, pixels_per_point, measure_points)
}

pub fn widest_label_points(
    labels: &[String; 2],
    pixels_per_point: f32,
    mut measure_points: impl FnMut(&str) -> f32,
) -> f32 {
    let [first_width, last_width] = labels.each_ref().map(|label| measure_points(label));

    first_width.max(last_width) + LABEL_PADDING_PIXELS / pixels_per_point.max(f32::MIN_POSITIVE)
}
