use melyth_screen_values::number_drag::NumberSpec;

pub enum ImageSheetSizes {}

impl ImageSheetSizes {
    pub const SOFT_MINIMUM: f64 = 1.0;
    pub const SOFT_MAXIMUM: f64 = 16384.0;
    pub const HARD_MINIMUM: f64 = 1.0;
    pub const HARD_MAXIMUM: f64 = 65536.0;
    pub const STEP: f64 = 1.0;

    pub fn spec() -> NumberSpec {
        NumberSpec {
            soft_minimum: Self::SOFT_MINIMUM,
            soft_maximum: Self::SOFT_MAXIMUM,
            hard_minimum: Self::HARD_MINIMUM,
            hard_maximum: Self::HARD_MAXIMUM,
            step: Self::STEP,
            is_integer: true,
            ..NumberSpec::default()
        }
    }
}
