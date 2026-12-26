use crate::panels::cpu_device_rows::{cpu_device_row_arrival, is_a_cpu_device_row, render_device_path};
use crate::panels::id_pointer_types::id_pointer_control;
use crate::panels::property_definitions::display_unit_token;
use crate::region::annotation_rows::annotation_property;
use crate::region::clip_editor_rows::clip_editor_property;
use crate::region::clip_marker_rows::clip_marker_property;
use crate::region::custom_property_reading::custom_property_reading;
use crate::region::gltf_variant_rows::gltf_variant_property;
use crate::region::keying_set_rows::keying_set_presence;
use crate::region::light_link_reading::light_link_property;
use crate::region::live_property::LiveProperty;
use crate::region::scene_list_rows::scene_list_check_property;
use crate::region::selected_curve_rows::selected_curve_property;
use crate::region::settings_row_reading::settings_row_property;
use crate::region::strip_tab_reading::{strip_element_path, strip_info_property};
use crate::region::stroke_layer_reading::stroke_mask_property;
use crate::region::symmetrize_rows::symmetrize_property;
use crate::region::text_editor_rows::text_editor_property;
use crate::region::workspace_rows::workspace_property;
use melyth_action_values::io::export::property::PropertyKind;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::io::export::property::{PropertyError, PropertyPath};
use melyth_engine_session::property_reading::PropertyReading;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

pub fn parse_engine_path(path: &str) -> Result<PropertyPath, PropertyError> {
    match path.strip_prefix("render.") {
        Some(_) => PropertyPath::parse(&format!("scene.{path}")),
        None => PropertyPath::parse(path),
    }
}

fn chosen_render_device(engine: &dyn SnapshotReads) -> Option<String> {
    let parsed = PropertyPath::parse(render_device_path()).ok()?;
    let reading = engine.property_reading(&parsed)?;

    match reading.value.or(reading.reference_default)? {
        PropertyValue::Choice(choice) => Some(choice),
        _ => None,
    }
}

fn cpu_device_arrival_of(engine: &dyn SnapshotReads, path: &str) -> Option<&'static str> {
    if !is_a_cpu_device_row(path) {
        return None;
    }

    let device = chosen_render_device(engine)?;

    cpu_device_row_arrival(path, &device)
}

pub fn live_property_of(engine: &dyn SnapshotReads, path: &str) -> LiveProperty {
    let element = strip_element_path(engine, path);
    let path = element.as_deref().unwrap_or(path);
    let skipped = cpu_device_arrival_of(engine, path);

    let mapped = settings_row_property(engine, path)
        .or_else(|| annotation_property(engine, path))
        .or_else(|| custom_property_reading(engine, path))
        .or_else(|| strip_info_property(engine, path))
        .or_else(|| text_editor_property(engine, path))
        .or_else(|| clip_editor_property(engine, path))
        .or_else(|| clip_marker_property(engine, path))
        .or_else(|| workspace_property(engine, path))
        .or_else(|| scene_list_check_property(engine, path))
        .or_else(|| keying_set_presence(engine, path))
        .or_else(|| stroke_mask_property(engine, path))
        .or_else(|| light_link_property(engine, path))
        .or_else(|| selected_curve_property(engine, path))
        .or_else(|| symmetrize_property(engine, path))
        .or_else(|| gltf_variant_property(engine, path));

    if let Some(property) = mapped {
        return match skipped {
            Some(arrival) => LiveProperty { settable: false, arrives: Some(arrival.to_owned()), ..property },
            None => property,
        };
    }

    let parsed = parse_engine_path(path).ok();
    let is_element = parsed.as_ref().is_some_and(|found| found.index.is_some());
    let reading = parsed.and_then(|found| engine.property_reading(&found));

    match reading {
        Some(reading) => LiveProperty {
            value: reading
                .value
                .as_ref()
                .or(reading.reference_default.as_ref())
                .map_or(ShownValue::Missing, PropertyValue::shown_value),
            control: control_of(&reading, is_element),
            settable: reading.settable && skipped.is_none(),
            arrives: skipped.map(str::to_owned).or_else(|| reading.arrives.map(str::to_owned)),
        },
        None => LiveProperty {
            value: ShownValue::Missing,
            control: None,
            settable: false,
            arrives: skipped.map(str::to_owned),
        },
    }
}

fn control_of(reading: &PropertyReading, is_element: bool) -> Option<PropertyControl> {
    let precision = u8::try_from(reading.precision).unwrap_or(3);
    let (minimum, maximum) = reading.soft_range;
    let unit = display_unit_token(reading.subtype, reading.unit);
    let array_length = if is_element { 1 } else { reading.array_length };

    match reading.kind {
        PropertyKind::Boolean if array_length <= 1 => Some(PropertyControl::Toggle),
        PropertyKind::Int | PropertyKind::Float if array_length > 1 => {
            if reading.subtype.contains("COLOR") {
                return Some(PropertyControl::Colour { has_alpha: reading.array_length == 4 });
            }

            Some(PropertyControl::Vector {
                length: u8::try_from(reading.array_length).unwrap_or(3),
                minimum,
                maximum,
                precision,
                unit,
            })
        }
        PropertyKind::Int | PropertyKind::Float if reading.subtype == "FACTOR" || reading.subtype == "PERCENTAGE" => {
            Some(PropertyControl::Slider { minimum, maximum, precision, unit })
        }
        PropertyKind::Int | PropertyKind::Float => {
            Some(PropertyControl::Number { minimum, maximum, step: reading.step, precision, unit, soft_range: None })
        }
        PropertyKind::Enum => Some(PropertyControl::Choice { options: offered_options_of(reading), expanded: false }),
        PropertyKind::String | PropertyKind::Pointer if !reading.choices.is_empty() => {
            Some(PropertyControl::Search { options: offered_options_of(reading) })
        }
        PropertyKind::String => Some(PropertyControl::Text),
        PropertyKind::Pointer => id_pointer_control(reading.pointed_type),
        _ => None,
    }
}

fn offered_options_of(reading: &PropertyReading) -> Vec<ChoiceOption> {
    reading
        .choices
        .iter()
        .map(|choice| ChoiceOption {
            identifier: choice.identifier.clone(),
            label: choice.name.clone(),
            icon: None,
            tooltip: None,
            arrives: choice.arrives.clone(),
        })
        .collect()
}
