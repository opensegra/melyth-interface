#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DisplayUnit<'token> {
    Plain,
    Length,
    Rotation,
    Pixel,
    Percentage,
    Suffix(&'static str),
    Literal(&'token str),
}

struct LengthUnit {
    suffix: &'static str,
    metres: f64,
}

const LENGTH_UNITS: [LengthUnit; 5] = [
    LengthUnit { suffix: "km", metres: 1000.0 },
    LengthUnit { suffix: "m", metres: 1.0 },
    LengthUnit { suffix: "cm", metres: 0.01 },
    LengthUnit { suffix: "mm", metres: 0.001 },
    LengthUnit { suffix: "µm", metres: 0.000_001 },
];
const BASE_LENGTH_INDEX: usize = 1;
const FIT_EPSILON: f64 = 1e-6;
const MOST_DECIMALS: i32 = 6;
const DEGREES_SUFFIX: &str = "°";
const PIXEL_SUFFIX: &str = "px";
const PERCENT_SUFFIX: &str = "%";
const SUFFIXES_WITHOUT_SPACE: [&str; 4] = ["°", "%", "′", "″"];

impl<'token> DisplayUnit<'token> {
    pub fn of_token(token: Option<&'token str>) -> Self {
        match token.unwrap_or("") {
            "" | "NONE" | "TIME" => Self::Plain,
            "LENGTH" => Self::Length,
            "ROTATION" => Self::Rotation,
            "PIXEL" | "PIXEL_DIAMETER" => Self::Pixel,
            "PERCENTAGE" => Self::Percentage,
            "CAMERA" => Self::Suffix("mm"),
            "TIME_ABSOLUTE" => Self::Suffix("s"),
            "COLOR_TEMPERATURE" => Self::Suffix("K"),
            "ACCELERATION" => Self::Suffix("m/s²"),
            "VELOCITY" => Self::Suffix("m/s"),
            "MASS" => Self::Suffix("kg"),
            "AREA" => Self::Suffix("m²"),
            "VOLUME" => Self::Suffix("m³"),
            "POWER" => Self::Suffix("W"),
            "WAVELENGTH" => Self::Suffix("nm"),
            "FREQUENCY" => Self::Suffix("Hz"),
            literal => Self::Literal(literal),
        }
    }

    pub fn shown_real_text(self, number: f64, precision: u8) -> String {
        let number = if number == 0.0 { 0.0 } else { number };

        match self {
            Self::Plain => format!("{number:.prec$}", prec = usize::from(precision)),
            Self::Pixel => format!("{number:.prec$} {PIXEL_SUFFIX}", prec = usize::from(precision)),
            Self::Percentage => format!("{number:.prec$}{PERCENT_SUFFIX}", prec = usize::from(precision)),
            Self::Length => {
                let unit = &LENGTH_UNITS[best_length_index(number)];

                format!("{} {}", stripped_text(number / unit.metres, precision), unit.suffix)
            }
            Self::Rotation => format!("{}{DEGREES_SUFFIX}", stripped_text(number.to_degrees(), precision)),
            Self::Suffix(suffix) => format!("{} {suffix}", stripped_text(number, precision)),
            Self::Literal(suffix) => {
                format!("{number:.prec$}{}{suffix}", spacing_before(suffix), prec = usize::from(precision))
            }
        }
    }

    pub fn shown_whole_text(self, number: i64) -> String {
        match self {
            Self::Pixel => format!("{number} {PIXEL_SUFFIX}"),
            Self::Percentage => format!("{number}{PERCENT_SUFFIX}"),
            Self::Literal(suffix) => format!("{number}{}{suffix}", spacing_before(suffix)),
            _ => number.to_string(),
        }
    }

    pub fn editing_number(self, number: f64) -> f64 {
        match self {
            Self::Rotation => number.to_degrees(),
            _ => number,
        }
    }

    pub fn typed_number(self, typed: &str) -> Option<f64> {
        let trimmed = typed.trim();

        match self {
            Self::Length => typed_length(trimmed),
            Self::Rotation => {
                let degrees = trimmed.strip_suffix(DEGREES_SUFFIX).unwrap_or(trimmed).trim().parse::<f64>().ok()?;

                Some(degrees.to_radians())
            }
            Self::Pixel => trimmed.strip_suffix(PIXEL_SUFFIX).unwrap_or(trimmed).trim().parse().ok(),
            Self::Percentage => trimmed.strip_suffix(PERCENT_SUFFIX).unwrap_or(trimmed).trim().parse().ok(),
            Self::Suffix(suffix) => trimmed.strip_suffix(suffix).unwrap_or(trimmed).trim().parse().ok(),
            Self::Literal(suffix) => trimmed.strip_suffix(suffix).unwrap_or(trimmed).trim().parse().ok(),
            Self::Plain => trimmed.parse().ok(),
        }
    }
}

fn spacing_before(suffix: &str) -> &'static str {
    if SUFFIXES_WITHOUT_SPACE.contains(&suffix) { "" } else { " " }
}

fn best_length_index(metres: f64) -> usize {
    let magnitude = metres.abs();
    if magnitude == 0.0 {
        return BASE_LENGTH_INDEX;
    }

    LENGTH_UNITS
        .iter()
        .position(|unit| magnitude >= unit.metres * (1.0 - FIT_EPSILON))
        .unwrap_or(LENGTH_UNITS.len() - 1)
}

fn typed_length(typed: &str) -> Option<f64> {
    for unit in &LENGTH_UNITS {
        if let Some(number_text) = typed.strip_suffix(unit.suffix) {
            let number_text = number_text.trim();
            let ends_in_letter = number_text.chars().last().is_some_and(char::is_alphabetic);

            if !ends_in_letter && let Ok(number) = number_text.parse::<f64>() {
                return Some(number * unit.metres);
            }
        }
    }

    typed.parse().ok()
}

fn integer_digits(number: f64) -> i32 {
    if number == 0.0 { 0 } else { number.abs().log10().floor() as i32 + 1 }
}

fn stripped_text(number: f64, precision: u8) -> String {
    let decimals = (i32::from(precision) - integer_digits(number)).clamp(0, MOST_DECIMALS) as usize;
    let written = format!("{number:.decimals$}");
    let kept = if written.contains('.') { written.trim_end_matches('0').trim_end_matches('.') } else { &written };

    if kept == "-0" { "0".to_owned() } else { kept.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_show_the_reference_metric_text() {
        let length = DisplayUnit::of_token(Some("LENGTH"));

        assert_eq!(length.shown_real_text(0.0, 5), "0 m");
        assert_eq!(length.shown_real_text(1.0, 5), "1 m");
        assert_eq!(length.shown_real_text(1.234_567, 5), "1.2346 m");
        assert_eq!(length.shown_real_text(0.5, 5), "50 cm");
        assert_eq!(length.shown_real_text(-2.0, 5), "-2 m");
    }

    #[test]
    fn rotations_show_degrees_and_parse_back_to_radians() {
        let rotation = DisplayUnit::of_token(Some("ROTATION"));

        assert_eq!(rotation.shown_real_text(0.0, 5), "0°");
        assert_eq!(rotation.shown_real_text(std::f64::consts::FRAC_PI_2, 5), "90°");

        let typed = rotation.typed_number("90°").unwrap_or_default();

        assert!((typed - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    }

    #[test]
    fn whole_numbers_take_only_pixel_and_percentage_suffixes() {
        assert_eq!(DisplayUnit::of_token(Some("TIME")).shown_whole_text(250), "250");
        assert_eq!(DisplayUnit::of_token(Some("PIXEL")).shown_whole_text(1920), "1920 px");
        assert_eq!(DisplayUnit::of_token(Some("PERCENTAGE")).shown_whole_text(100), "100%");
    }

    #[test]
    fn a_written_suffix_is_shown_as_given() {
        assert_eq!(DisplayUnit::of_token(Some("°")).shown_real_text(30.0, 1), "30.0°");
        assert_eq!(DisplayUnit::of_token(Some("ms")).shown_whole_text(200), "200 ms");
    }

    #[test]
    fn typed_lengths_read_their_unit() {
        let length = DisplayUnit::Length;

        assert_eq!(length.typed_number("50 cm"), Some(0.5));
        assert_eq!(length.typed_number("2"), Some(2.0));
        assert_eq!(length.typed_number("3 m"), Some(3.0));
    }
}
