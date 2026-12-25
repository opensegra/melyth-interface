const DECADE_MULTIPLES: [f32; 4] = [1.0, 2.0, 5.0, 10.0];

pub fn value_step(points_per_value: f32, smallest_gap_points: f32) -> f32 {
    if points_per_value <= 0.0 || !points_per_value.is_finite() {
        return 1.0;
    }

    let smallest_step = smallest_gap_points / points_per_value;
    let decade = 10.0_f32.powf(smallest_step.log10().floor());
    let multiple = DECADE_MULTIPLES.iter().copied().find(|multiple| multiple * decade >= smallest_step);

    multiple.unwrap_or(10.0) * decade
}

pub fn value_label(shown_value: f32, step: f32) -> String {
    let decimals = if step >= 1.0 { 0 } else { (-step.log10().floor()).clamp(0.0, 6.0) as usize };
    let rounded = if shown_value.abs() < step * 0.5 { 0.0 } else { shown_value };

    format!("{rounded:.decimals$}")
}
