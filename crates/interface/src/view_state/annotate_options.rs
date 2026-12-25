use std::collections::BTreeMap;

use melyth_action_values::grease_pencil::annotation::ArrowEnd;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::names::variant_names::named_variant;
use melyth_interface_orchestrator::annotation_gesture::AnnotateOptions;

pub const ERASER_RADIUS_KEY: &str = "annotate.eraser_radius";
const AXIS_STEP_KEY: &str = "annotate.axis_step";
const STEP_KEY: &str = "annotate.step";
const STABILIZES_KEY: &str = "annotate.use_stabilizer";
const STABILIZER_RADIUS_KEY: &str = "annotate.stabilizer_radius";
const STABILIZER_FACTOR_KEY: &str = "annotate.stabilizer_factor";
const ARROW_KEYS: [&str; 2] = ["annotate.arrow_start", "annotate.arrow_end"];

pub const ERASER_RADIUS_PREFERENCE: &str = "PreferencesEdit.grease_pencil_eraser_radius";

pub static ANNOTATE_PREFERENCES: [(&str, &str); 3] = [
    (ERASER_RADIUS_PREFERENCE, ERASER_RADIUS_KEY),
    ("PreferencesEdit.grease_pencil_manhattan_distance", AXIS_STEP_KEY),
    ("PreferencesEdit.grease_pencil_euclidean_distance", STEP_KEY),
];

pub fn annotate_setting_of(preference: &ShownValue) -> Option<ShownValue> {
    match preference {
        ShownValue::Real(real) => Some(ShownValue::Whole(real.round() as i64)),
        ShownValue::Whole(whole) => Some(ShownValue::Whole(*whole)),
        _ => None,
    }
}

fn number_of(values: &BTreeMap<String, ShownValue>, key: &str) -> Option<f32> {
    match values.get(key)? {
        ShownValue::Real(real) => Some(*real as f32),
        ShownValue::Whole(whole) => Some(*whole as f32),
        _ => None,
    }
}

fn arrow_of(values: &BTreeMap<String, ShownValue>, key: &str) -> ArrowEnd {
    match values.get(key) {
        Some(ShownValue::Choice(chosen) | ShownValue::Text(chosen)) => {
            named_variant::<ArrowEnd>(chosen).unwrap_or_default()
        }
        _ => ArrowEnd::default(),
    }
}

pub fn annotate_options_of(values: &BTreeMap<String, ShownValue>) -> AnnotateOptions {
    let standard = AnnotateOptions::default();

    AnnotateOptions {
        stabilizes: matches!(values.get(STABILIZES_KEY), Some(ShownValue::Flag(true))),
        stabilizer_radius_pixels: number_of(values, STABILIZER_RADIUS_KEY).unwrap_or(standard.stabilizer_radius_pixels),
        stabilizer_factor: number_of(values, STABILIZER_FACTOR_KEY).unwrap_or(standard.stabilizer_factor),
        arrows: ARROW_KEYS.map(|key| arrow_of(values, key)),
        eraser_radius_pixels: number_of(values, ERASER_RADIUS_KEY).unwrap_or(standard.eraser_radius_pixels),
        axis_step_pixels: number_of(values, AXIS_STEP_KEY).unwrap_or(standard.axis_step_pixels),
        step_pixels: number_of(values, STEP_KEY).unwrap_or(standard.step_pixels),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::property_definitions::property_definition;
    use crate::viewport_chrome::last_operation_fields::tool_header_fields_of;

    #[test]
    fn the_tool_header_rows_are_the_options_a_stroke_reads() {
        let keys = [STABILIZES_KEY, STABILIZER_RADIUS_KEY, STABILIZER_FACTOR_KEY, ERASER_RADIUS_KEY];
        let rows: Vec<&str> = ["annotate", "annotate_line", "annotate_eraser"]
            .into_iter()
            .filter_map(tool_header_fields_of)
            .flatten()
            .map(|field| field.key)
            .collect();

        assert!(keys.iter().chain(&ARROW_KEYS).all(|key| rows.contains(key)), "{rows:?}");
    }

    #[test]
    fn the_annotate_preferences_are_recorded_and_start_at_the_standard_options() {
        let values: BTreeMap<String, ShownValue> = ANNOTATE_PREFERENCES
            .iter()
            .filter_map(|(path, key)| {
                let recorded = property_definition(path)?;

                Some(((*key).to_owned(), annotate_setting_of(&recorded.default)?))
            })
            .collect();

        assert_eq!(values.len(), ANNOTATE_PREFERENCES.len());
        assert_eq!(annotate_options_of(&values), AnnotateOptions::default());
    }

    #[test]
    fn stored_values_replace_the_standard_options() {
        let values = BTreeMap::from([
            (STABILIZES_KEY.to_owned(), ShownValue::Flag(true)),
            (STABILIZER_RADIUS_KEY.to_owned(), ShownValue::Whole(50)),
            (ARROW_KEYS[1].to_owned(), ShownValue::Choice("ARROW_OPEN".to_owned())),
        ]);
        let options = annotate_options_of(&values);

        assert!(options.stabilizes);
        assert_eq!(options.stabilizer_radius_pixels, 50.0);
        assert_eq!(options.arrows, [ArrowEnd::None, ArrowEnd::ArrowOpen]);
        assert_eq!(annotate_options_of(&BTreeMap::new()), AnnotateOptions::default());
    }
}
