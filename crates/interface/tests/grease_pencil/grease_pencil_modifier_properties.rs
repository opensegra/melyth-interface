use melyth_action_values::grease_pencil::modifier::GreasePencilModifierSettings;
use melyth_action_values::grease_pencil::modifier::MODIFIER_TYPES;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_json_edge::embedded_data::{decoded_document, encoded_document_line};

mod grease_pencil_modifier_surfaces;

use grease_pencil_modifier_surfaces::{MODIFIER_SURFACES, ReferenceDefault, SurfaceProperty};

fn surface_properties(struct_name: &str) -> &'static [SurfaceProperty] {
    let surface = MODIFIER_SURFACES
        .iter()
        .find(|surface| surface.struct_name == struct_name)
        .unwrap_or_else(|| panic!("{struct_name} is not recorded"));

    assert!(!surface.properties.is_empty(), "{struct_name} has no property in the reference surface");

    surface.properties
}

fn referenced_names(settings: &GreasePencilModifierSettings) -> Vec<&'static str> {
    settings
        .objects()
        .into_iter()
        .map(|(name, _)| name)
        .chain(settings.materials().into_iter().map(|(name, _)| name))
        .collect()
}

fn changed_value(read: &PropertyValue) -> Option<PropertyValue> {
    match read {
        PropertyValue::Boolean(flag) => Some(PropertyValue::Boolean(!flag)),
        PropertyValue::Int(whole) => Some(PropertyValue::Int(whole + 3)),
        PropertyValue::Float(number) => Some(PropertyValue::Float(number + 0.25)),
        PropertyValue::Text(_) => Some(PropertyValue::Text("Group".to_owned())),
        PropertyValue::Booleans(flags) => Some(PropertyValue::Booleans(flags.iter().map(|flag| !flag).collect())),
        PropertyValue::Ints(numbers) => Some(PropertyValue::Ints(numbers.iter().map(|whole| whole + 3).collect())),
        PropertyValue::Floats(numbers) => {
            Some(PropertyValue::Floats(numbers.iter().map(|number| number + 0.25).collect()))
        }
        PropertyValue::Choice(_) | PropertyValue::Flags(_) => None,
    }
}

fn same_single_precision(written: f64, read: f64) -> bool {
    written as f32 == read as f32
}

fn reads_back_as(written: &PropertyValue, read: &PropertyValue) -> bool {
    match (written, read) {
        (PropertyValue::Float(wanted), PropertyValue::Float(found)) => same_single_precision(*wanted, *found),
        (PropertyValue::Floats(wanted), PropertyValue::Floats(found)) => {
            wanted.len() == found.len()
                && wanted.iter().zip(found).all(|(wanted, found)| same_single_precision(*wanted, *found))
        }
        (wanted, found) => wanted == found,
    }
}

fn settings_of(identifier: &str) -> GreasePencilModifierSettings {
    GreasePencilModifierSettings::with_defaults(identifier).unwrap_or_else(|| panic!("{identifier} has no settings"))
}

#[test]
fn every_recorded_grease_pencil_modifier_property_is_stored_and_reachable() {
    let mut counted = 0;

    for (identifier, _, struct_name) in MODIFIER_TYPES {
        let settings = settings_of(identifier);
        let referenced = referenced_names(&settings);

        for property in surface_properties(struct_name) {
            let name = property.name;

            if referenced.contains(&name) || !property.stored_kind {
                continue;
            }

            assert!(settings.read(name).is_some(), "{struct_name}.{name} is on the reference surface but not stored");

            counted += 1;
        }
    }

    assert!(counted >= 239, "{counted}");
}

#[test]
fn a_written_grease_pencil_modifier_property_reads_back_and_survives_a_saved_project() {
    for (identifier, _, struct_name) in MODIFIER_TYPES {
        let fresh = settings_of(identifier);
        let referenced = referenced_names(&fresh);
        let mut settings = settings_of(identifier);

        for property in surface_properties(struct_name) {
            let name = property.name;

            if referenced.contains(&name) || !property.stored_kind {
                continue;
            }

            let Some(read) = settings.read(name) else {
                panic!("{struct_name}.{name} is on the reference surface but not stored");
            };
            let Some(written) = changed_value(&read) else {
                continue;
            };

            assert!(settings.write(name, &written), "{struct_name}.{name} refuses a written value");

            let Some(again) = settings.read(name) else {
                panic!("{struct_name}.{name} stops reading after a write");
            };

            assert!(reads_back_as(&written, &again), "{struct_name}.{name}: wrote {written:?}, read {again:?}");
        }

        let saved = encoded_document_line(&settings).unwrap_or_else(|error| panic!("{struct_name}: {error}"));
        let loaded: GreasePencilModifierSettings =
            decoded_document(&saved).unwrap_or_else(|error| panic!("{struct_name}: {error}"));

        assert_eq!(loaded, settings, "{struct_name} does not survive a saved project");
    }
}

#[test]
fn a_fresh_grease_pencil_modifier_carries_the_reference_s_own_defaults() {
    let mut compared = 0;

    for (identifier, _, struct_name) in MODIFIER_TYPES {
        let settings = settings_of(identifier);
        let referenced = referenced_names(&settings);

        for property in surface_properties(struct_name) {
            let name = property.name;

            if referenced.contains(&name) || !property.stored_kind {
                continue;
            }

            let found = settings.read(name);

            match (property.fresh_default, found) {
                (ReferenceDefault::Flag(flag), Some(PropertyValue::Boolean(stored))) => {
                    assert_eq!(flag, stored, "{struct_name}.{name}");
                }
                (ReferenceDefault::Number { whole, .. }, Some(PropertyValue::Int(stored))) => {
                    assert_eq!(whole, Some(stored), "{struct_name}.{name}");
                }
                (ReferenceDefault::Number { real: wanted, .. }, Some(PropertyValue::Float(stored))) => {
                    assert!((wanted - stored).abs() <= 1e-5 * wanted.abs().max(1.0), "{struct_name}.{name}");
                }
                (ReferenceDefault::Choice(text), Some(PropertyValue::Choice(stored))) => {
                    assert_eq!(text, stored, "{struct_name}.{name}");
                }
                _ => continue,
            }

            compared += 1;
        }
    }

    assert!(compared >= 150, "{compared}");
}

#[test]
fn restrict_visible_points_is_the_build_modifier_s_percentage_timing() {
    let mut settings = settings_of("GREASE_PENCIL_BUILD");

    assert_eq!(settings.read("use_percentage"), Some(PropertyValue::Boolean(false)));
    assert_eq!(settings.read("time_mode"), Some(PropertyValue::Choice("FRAMES".to_owned())));

    assert!(settings.write("use_percentage", &PropertyValue::Boolean(true)));
    assert_eq!(settings.read("time_mode"), Some(PropertyValue::Choice("PERCENTAGE".to_owned())));

    assert!(settings.write("time_mode", &PropertyValue::Choice("DRAWSPEED".to_owned())));
    assert_eq!(settings.read("use_percentage"), Some(PropertyValue::Boolean(false)));

    assert!(settings.write("use_percentage", &PropertyValue::Boolean(false)));
    assert_eq!(settings.read("time_mode"), Some(PropertyValue::Choice("FRAMES".to_owned())));
}

#[test]
fn a_boolean_array_reads_and_writes_as_flags() {
    let mut settings = settings_of("LINEART");
    let mut bits = vec![false; 8];

    assert_eq!(settings.read("use_material_mask_bits"), Some(PropertyValue::Booleans(bits.clone())));

    bits[2] = true;

    assert!(settings.write("use_material_mask_bits", &PropertyValue::Booleans(bits.clone())));
    assert_eq!(settings.read("use_material_mask_bits"), Some(PropertyValue::Booleans(bits)));
}
