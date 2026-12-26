use std::collections::HashMap;
use std::sync::OnceLock;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::panels::solid_light_paths::solid_light_definition_key;
use crate::panels::theme_definition_keys::theme_definition_key;

#[derive(Clone, Debug, PartialEq)]
pub struct PanelPropertyDefinition {
    pub path: String,
    pub name: String,
    pub control: PropertyControl,
    pub default: ShownValue,
    pub tooltip: Option<String>,
}

impl PanelPropertyDefinition {
    pub fn identifier(&self) -> &str {
        self.path.rsplit('.').next().unwrap_or(&self.path)
    }
}

const DEFINITION_FIELD_COUNT: usize = 14;

const DEFINITION_SOURCES: [&str; 11] = [
    include_str!("../../data/interface/panels/property_definitions_aov_to_byte_int_attribute.tsv"),
    include_str!(
        "../../data/interface/panels/property_definitions_byte_int_attribute_value_to_dynamic_paint_surface.tsv"
    ),
    include_str!("../../data/interface/panels/property_definitions_dynamic_paint_surface_to_gizmo.tsv"),
    include_str!("../../data/interface/panels/property_definitions_gizmo_to_image_strip.tsv"),
    include_str!("../../data/interface/panels/property_definitions_image_strip_to_menu.tsv"),
    include_str!("../../data/interface/panels/property_definitions_menu_to_object.tsv"),
    include_str!("../../data/interface/panels/property_definitions_object_to_preferences_view.tsv"),
    include_str!("../../data/interface/panels/property_definitions_preferences_view_to_solidify_modifier.tsv"),
    include_str!("../../data/interface/panels/property_definitions_solidify_modifier_to_texture.tsv"),
    include_str!("../../data/interface/panels/property_definitions_texture_to_view3d_overlay.tsv"),
    include_str!("../../data/interface/panels/property_definitions_view3d_overlay_to_view3d_ot_select_box.tsv"),
];

struct DefinitionSlot {
    line: &'static str,
    parsed: OnceLock<Option<PanelPropertyDefinition>>,
}

static DEFINITION_SLOTS_BY_PATH: OnceLock<HashMap<&'static str, DefinitionSlot>> = OnceLock::new();

pub fn block_definition_key(path: &str) -> Option<String> {
    theme_definition_key(path).or_else(|| solid_light_definition_key(path))
}

pub fn property_definition(path: &str) -> Option<&'static PanelPropertyDefinition> {
    let slots = DEFINITION_SLOTS_BY_PATH.get_or_init(indexed_definition_lines);
    let slot = match slots.get(path) {
        Some(slot) => slot,
        None => slots.get(block_definition_key(path)?.as_str())?,
    };

    slot.parsed.get_or_init(|| parsed_definition(slot.line)).as_ref()
}

static DEFINITION_PATHS_BY_OWNER: OnceLock<HashMap<&'static str, Vec<&'static str>>> = OnceLock::new();

pub fn definitions_of_owner(owner: &str) -> Vec<&'static PanelPropertyDefinition> {
    let paths_by_owner = DEFINITION_PATHS_BY_OWNER.get_or_init(|| {
        let mut paths_by_owner: HashMap<&'static str, Vec<&'static str>> = HashMap::new();

        for line in definition_lines() {
            let path = line.split_once('\t').map_or(line, |(path, _)| path);
            if let Some((line_owner, _)) = path.split_once('.') {
                paths_by_owner.entry(line_owner).or_default().push(path);
            }
        }

        paths_by_owner
    });

    paths_by_owner
        .get(owner)
        .map_or_else(Vec::new, |paths| paths.iter().filter_map(|path| property_definition(path)).collect())
}

fn definition_lines() -> impl Iterator<Item = &'static str> {
    DEFINITION_SOURCES.iter().flat_map(|source| source.lines()).filter(|line| !line.is_empty())
}

fn indexed_definition_lines() -> HashMap<&'static str, DefinitionSlot> {
    let mut slots = HashMap::with_capacity(4096);

    for line in definition_lines() {
        let path = line.split_once('\t').map_or(line, |(path, _)| path);
        slots.entry(path).or_insert_with(|| DefinitionSlot { line, parsed: OnceLock::new() });
    }

    slots
}

struct NumberRange {
    soft_minimum: f64,
    soft_maximum: f64,
    step: f64,
    precision: u8,
}

fn parsed_definition(line: &str) -> Option<PanelPropertyDefinition> {
    let fields: Vec<&str> = line.split('\t').collect();
    if fields.len() != DEFINITION_FIELD_COUNT {
        return None;
    }

    let kind = fields[3];
    let array_length = fields[6].parse::<u8>().unwrap_or(0);
    let precision = if kind == "Float" { fields[12].parse::<u8>().unwrap_or(0) } else { 0 };
    let range = NumberRange {
        soft_minimum: parsed_number(fields[9]),
        soft_maximum: parsed_number(fields[10]),
        step: parsed_number(fields[11]),
        precision,
    };
    let control = control_of_kind(kind, fields[4], fields[5], array_length, range);

    Some(PanelPropertyDefinition {
        path: fields[0].to_owned(),
        name: fields[1].to_owned(),
        control,
        default: decoded_default(fields[13]),
        tooltip: (!fields[2].is_empty()).then(|| fields[2].to_owned()),
    })
}

fn parsed_number(text: &str) -> f64 {
    match text {
        "inf" => f64::INFINITY,
        "-inf" => f64::NEG_INFINITY,
        _ => text.parse().unwrap_or(0.0),
    }
}

fn control_of_kind(kind: &str, subtype: &str, unit: &str, array_length: u8, range: NumberRange) -> PropertyControl {
    let is_number = kind == "Float" || kind == "Int";

    match kind {
        "Boolean" => PropertyControl::Toggle,
        "Enum" | "EnumFlags" | "Pointer" => PropertyControl::Choice { options: Vec::new(), expanded: false },
        "Float" if matches!(subtype, "COLOR" | "COLOR_GAMMA") => {
            PropertyControl::Colour { has_alpha: array_length == 4 }
        }
        _ if is_number && array_length > 0 => PropertyControl::Vector {
            length: array_length,
            minimum: range.soft_minimum,
            maximum: range.soft_maximum,
            precision: range.precision,
            unit: display_unit_token(subtype, unit),
        },
        _ if is_number && (subtype == "FACTOR" || subtype == "PERCENTAGE") => PropertyControl::Slider {
            minimum: range.soft_minimum,
            maximum: range.soft_maximum,
            precision: range.precision,
            unit: (subtype == "PERCENTAGE").then(|| subtype.to_owned()),
        },
        _ if is_number => PropertyControl::Number {
            minimum: range.soft_minimum,
            maximum: range.soft_maximum,
            step: range.step,
            precision: range.precision,
            unit: display_unit_token(subtype, unit),
            soft_range: None,
        },
        _ => PropertyControl::Text,
    }
}

pub fn display_unit_token(subtype: &str, unit: &str) -> Option<String> {
    match subtype {
        "PIXEL" | "PIXEL_DIAMETER" => Some(subtype.to_owned()),
        _ => (!unit.is_empty() && unit != "NONE").then(|| unit.to_owned()),
    }
}

fn decoded_default(encoded: &str) -> ShownValue {
    let Some((tag, body)) = encoded.split_once(':') else {
        return ShownValue::Missing;
    };

    let reals = || body.split(',').map(|part| part.parse::<f64>().unwrap_or(0.0)).collect::<Vec<f64>>();
    let flags = || body.split(',').map(|part| part == "1").collect::<Vec<bool>>();

    match tag {
        "b" => ShownValue::Flag(body == "1"),
        "bs" => ShownValue::Flags(flags()),
        "i" => body.parse::<f64>().map_or(ShownValue::Missing, |whole| ShownValue::Whole(whole as i64)),
        "f" => body.parse::<f64>().map_or(ShownValue::Missing, ShownValue::Real),
        "is" | "fs" => ShownValue::Reals(reals()),
        "c" => ShownValue::Choice(body.to_owned()),
        "flags" => ShownValue::Text(body.to_owned()),
        "t" => ShownValue::Text(unescaped_text(body)),
        _ => ShownValue::Missing,
    }
}

fn unescaped_text(body: &str) -> String {
    if !body.contains('\\') {
        return body.to_owned();
    }

    let mut text = String::with_capacity(body.len());
    let mut characters = body.chars();

    while let Some(character) = characters.next() {
        if character != '\\' {
            text.push(character);
            continue;
        }

        match characters.next() {
            Some('n') => text.push('\n'),
            Some('t') => text.push('\t'),
            Some(other) => text.push(other),
            None => text.push('\\'),
        }
    }

    text
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    #[test]
    fn indexing_every_definition_table_is_fast() {
        let started = Instant::now();
        let slots = indexed_definition_lines();
        let elapsed = started.elapsed();

        assert_eq!(slots.len(), definition_lines().count());
        assert!(elapsed.as_secs_f64() < 0.005, "parsing took {elapsed:?}");
    }

    #[test]
    fn every_definition_line_parses() {
        let unparsed: Vec<&str> = definition_lines().filter(|line| parsed_definition(line).is_none()).collect();

        assert!(unparsed.is_empty(), "unparsed definition lines: {unparsed:?}");
    }

    #[test]
    fn controls_follow_the_engine_property_row() {
        let engine = property_definition("RenderSettings.engine").map(|definition| &definition.control);
        let samples = property_definition("SceneEEVEE.taa_samples").map(|definition| &definition.control);

        assert_eq!(engine, Some(&PropertyControl::Choice { options: Vec::new(), expanded: false }));
        assert!(matches!(samples, Some(PropertyControl::Number { precision: 0, .. })));
        assert!(matches!(
            property_definition("World.color").map(|definition| &definition.control),
            Some(PropertyControl::Colour { has_alpha: false })
        ));
        assert!(matches!(
            property_definition("RenderSettings.resolution_x").map(|definition| &definition.control),
            Some(PropertyControl::Number { unit: Some(unit), .. }) if unit == "PIXEL"
        ));
        assert_eq!(
            property_definition("AOV.type").map(|definition| &definition.default),
            Some(&ShownValue::Choice("COLOR".to_owned()))
        );
    }
}
