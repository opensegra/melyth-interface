use std::collections::HashMap;
use std::sync::OnceLock;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

const OPERATION_FIELDS_TSV: &str = include_str!("../../data/interface/viewport_chrome/operation_fields.tsv");
const TOOL_HEADER_FIELDS_TSV: &str = include_str!("../../data/interface/viewport_chrome/tool_header_fields.tsv");
const CHOICE_SEPARATOR: char = ';';
const LABEL_SEPARATOR: char = '=';
const LIST_SEPARATOR: char = ',';
const CLAUSE_SEPARATOR: char = '&';
const ALTERNATIVE_SEPARATOR: char = '|';
const FADES_MARK: char = '~';
const WORLD_TOKEN: &str = "world";
const RADIANS_TOKEN: &str = "radians";
const DEFAULT_VECTOR_LENGTH: u8 = 3;

pub const AXIS_SEPARATOR: char = '#';
pub const AXIS_NAMES: [&str; 3] = ["X", "Y", "Z"];
pub const NESTED_SEPARATOR: char = '.';

#[derive(Clone, Debug, PartialEq)]
pub enum FieldControl {
    Toggle,
    Choice { options: Vec<(&'static str, &'static str)> },
    Listed { options: Vec<(&'static str, &'static str)> },
    Flags { options: Vec<(&'static str, &'static str)> },
    Axes,
    Number { minimum: f64, maximum: f64, precision: u8 },
    Whole { minimum: f64, maximum: f64 },
    Degrees { minimum: f64, maximum: f64 },
    Text,
    Note { shown: &'static str },
    Vector { unit: &'static str, length: u8, world: bool, radians: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldCondition {
    pub key: &'static str,
    pub values: Vec<&'static str>,
    pub equal: bool,
}

impl FieldCondition {
    pub fn holds(&self, values: &HashMap<String, ShownValue>, path_of: &impl Fn(&str) -> String) -> bool {
        let current = match values.get(&path_of(self.key)) {
            Some(ShownValue::Flag(flag)) => flag.to_string(),
            Some(ShownValue::Choice(text) | ShownValue::Text(text)) => text.clone(),
            Some(ShownValue::Whole(whole)) => whole.to_string(),
            _ => String::new(),
        };

        self.values.iter().any(|listed| *listed == current) == self.equal
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AlternateLabel {
    pub conditions: Vec<FieldCondition>,
    pub label: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OperationField {
    pub control: FieldControl,
    pub label: &'static str,
    pub alternate_label: Option<AlternateLabel>,
    pub key: &'static str,
    pub default: &'static str,
    pub conditions: Vec<FieldCondition>,
    pub fades: bool,
}

fn all_hold(
    conditions: &[FieldCondition],
    values: &HashMap<String, ShownValue>,
    path_of: &impl Fn(&str) -> String,
) -> bool {
    conditions.iter().all(|condition| condition.holds(values, path_of))
}

impl OperationField {
    pub fn key(&self) -> &'static str {
        self.key
    }

    pub fn default_shown(&self) -> ShownValue {
        let number = || self.default.trim().parse::<f64>().unwrap_or(0.0);

        match &self.control {
            FieldControl::Toggle => ShownValue::Flag(self.default == "1"),
            FieldControl::Choice { options } | FieldControl::Listed { options } => {
                ShownValue::Choice(if self.default.is_empty() {
                    options.first().map_or_else(String::new, |(identifier, _)| (*identifier).to_owned())
                } else {
                    self.default.to_owned()
                })
            }
            FieldControl::Flags { .. } | FieldControl::Text | FieldControl::Axes | FieldControl::Note { .. } => {
                ShownValue::Text(self.default.to_owned())
            }
            FieldControl::Number { .. } | FieldControl::Degrees { .. } => ShownValue::Real(number()),
            FieldControl::Whole { .. } => ShownValue::Whole(number().round() as i64),
            FieldControl::Vector { .. } => ShownValue::Reals(
                self.default.split(LIST_SEPARATOR).filter_map(|part| part.trim().parse::<f64>().ok()).collect(),
            ),
        }
    }

    pub fn axis_defaults(&self) -> [bool; 3] {
        let mut flags = self.default.split(LIST_SEPARATOR).map(|part| part.trim() == "1");

        [flags.next().unwrap_or(false), flags.next().unwrap_or(false), flags.next().unwrap_or(false)]
    }

    pub fn is_shown(&self, values: &HashMap<String, ShownValue>, path_of: impl Fn(&str) -> String) -> bool {
        self.fades || all_hold(&self.conditions, values, &path_of)
    }

    pub fn is_enabled(&self, values: &HashMap<String, ShownValue>, path_of: impl Fn(&str) -> String) -> bool {
        !self.fades || all_hold(&self.conditions, values, &path_of)
    }

    pub fn shown_label(&self, values: &HashMap<String, ShownValue>, path_of: impl Fn(&str) -> String) -> &'static str {
        match &self.alternate_label {
            Some(alternate) if all_hold(&alternate.conditions, values, &path_of) => alternate.label,
            _ => self.label,
        }
    }
}

fn options_of(column: &'static str) -> Vec<(&'static str, &'static str)> {
    column.split(CHOICE_SEPARATOR).filter_map(|pair| pair.split_once(LABEL_SEPARATOR)).collect()
}

fn range_of(column: &str) -> (f64, f64, u8) {
    let mut parts = column.split(LIST_SEPARATOR).map(str::trim);
    let minimum = parts.next().and_then(|part| part.parse().ok()).unwrap_or(f64::MIN);
    let maximum = parts.next().and_then(|part| part.parse().ok()).unwrap_or(f64::MAX);
    let precision = parts.next().and_then(|part| part.parse().ok()).unwrap_or(3);

    (minimum, maximum, precision)
}

fn vector_of(column: &'static str) -> FieldControl {
    let mut tokens = column.split(LIST_SEPARATOR).map(str::trim);
    let unit = tokens.next().unwrap_or("");
    let rest: Vec<&str> = tokens.collect();
    let length = rest.iter().find_map(|token| token.parse::<u8>().ok()).unwrap_or(DEFAULT_VECTOR_LENGTH);

    FieldControl::Vector { unit, length, world: rest.contains(&WORLD_TOKEN), radians: rest.contains(&RADIANS_TOKEN) }
}

fn clause_of(clause: &'static str) -> Option<FieldCondition> {
    if let Some((key, listed)) = clause.split_once("!=") {
        return Some(FieldCondition { key, values: listed.split(ALTERNATIVE_SEPARATOR).collect(), equal: false });
    }

    clause.split_once('=').map(|(key, listed)| FieldCondition {
        key,
        values: listed.split(ALTERNATIVE_SEPARATOR).collect(),
        equal: true,
    })
}

fn conditions_of(column: &'static str) -> Vec<FieldCondition> {
    column.split(CLAUSE_SEPARATOR).filter(|clause| !clause.is_empty()).filter_map(clause_of).collect()
}

fn label_of(column: &'static str) -> (&'static str, Option<AlternateLabel>) {
    let mut parts = column.splitn(3, CHOICE_SEPARATOR);
    let label = parts.next().unwrap_or("");
    let alternate = match (parts.next(), parts.next()) {
        (Some(condition), Some(other)) => Some(AlternateLabel { conditions: conditions_of(condition), label: other }),
        _ => None,
    };

    (label, alternate)
}

fn field_of(line: &'static str) -> Option<(&'static str, OperationField)> {
    let columns: Vec<&'static str> = line.split('\t').collect();
    let [kind, control, label, key, default, extra, condition] = columns.as_slice() else { return None };

    let (minimum, maximum, precision) = range_of(extra);
    let control = match *control {
        "toggle" => FieldControl::Toggle,
        "choice" => FieldControl::Choice { options: options_of(extra) },
        "listed" => FieldControl::Listed { options: options_of(extra) },
        "flags" => FieldControl::Flags { options: options_of(extra) },
        "axes" => FieldControl::Axes,
        "number" => FieldControl::Number { minimum, maximum, precision },
        "whole" => FieldControl::Whole { minimum, maximum },
        "degrees" => FieldControl::Degrees { minimum, maximum },
        "text" => FieldControl::Text,
        "note" => FieldControl::Note { shown: extra },
        "vector" => vector_of(extra),
        _ => return None,
    };
    let (label, alternate_label) = label_of(label);
    let fades = condition.starts_with(FADES_MARK);
    let conditions = conditions_of(condition.trim_start_matches(FADES_MARK));

    Some((kind, OperationField { control, label, alternate_label, key, default, conditions, fades }))
}

type FieldTable = Vec<(&'static str, Vec<OperationField>)>;

fn table_of(text: &'static str) -> FieldTable {
    let mut table: FieldTable = Vec::new();

    for (kind, field) in text.lines().filter_map(field_of) {
        match table.iter_mut().find(|(listed, _)| *listed == kind) {
            Some((_, fields)) => fields.push(field),
            None => table.push((kind, vec![field])),
        }
    }

    table
}

fn operation_table() -> &'static FieldTable {
    static TABLE: OnceLock<FieldTable> = OnceLock::new();

    TABLE.get_or_init(|| table_of(OPERATION_FIELDS_TSV))
}

fn tool_header_table() -> &'static FieldTable {
    static TABLE: OnceLock<FieldTable> = OnceLock::new();

    TABLE.get_or_init(|| table_of(TOOL_HEADER_FIELDS_TSV))
}

fn tool_header_map() -> &'static HashMap<&'static str, &'static [OperationField]> {
    static MAP: OnceLock<HashMap<&'static str, &'static [OperationField]>> = OnceLock::new();

    MAP.get_or_init(|| tool_header_table().iter().map(|(kind, fields)| (*kind, fields.as_slice())).collect())
}

fn operation_map() -> &'static HashMap<&'static str, &'static [OperationField]> {
    static MAP: OnceLock<HashMap<&'static str, &'static [OperationField]>> = OnceLock::new();

    MAP.get_or_init(|| operation_table().iter().map(|(kind, fields)| (*kind, fields.as_slice())).collect())
}

pub fn tool_header_fields_of(kind: &str) -> Option<&'static [OperationField]> {
    tool_header_map().get(kind).copied()
}

pub fn tool_header_kinds() -> impl Iterator<Item = &'static str> {
    tool_header_table().iter().map(|(kind, _)| *kind)
}

pub fn operation_fields_of(kind: &str) -> Option<&'static [OperationField]> {
    operation_map().get(kind).copied()
}

pub fn operation_field_of(kind: &str, key: &str) -> Option<&'static OperationField> {
    operation_fields_of(kind)?.iter().find(|field| field.key == key)
}

pub fn adjustable_kinds() -> impl Iterator<Item = &'static str> {
    operation_table().iter().map(|(kind, _)| *kind)
}
