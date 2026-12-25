const GRID_MULTIPLES: [f64; 3] = [1.0, 2.0, 5.0];

pub enum GridStep {}

impl GridStep {
    pub fn smallest(points_per_unit: f64, minimum_spacing: f64) -> f64 {
        if points_per_unit <= 0.0 || minimum_spacing <= 0.0 {
            return 1.0;
        }

        let mut decade = 10f64.powf((minimum_spacing / points_per_unit).log10().floor());

        loop {
            if let Some(multiple) =
                GRID_MULTIPLES.into_iter().find(|multiple| multiple * decade * points_per_unit >= minimum_spacing)
            {
                return multiple * decade;
            }

            decade *= 10.0;
        }
    }

    pub fn label(grid_value: f64, step: f64) -> String {
        let decimals = (-step.log10()).ceil().max(0.0) as usize;
        let shown = if grid_value.abs() < step / 2.0 { 0.0 } else { grid_value };

        format!("{shown:.decimals$}")
    }
}
