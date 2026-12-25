use melyth_action_values::document::custom_properties::CustomPropertyEdit;
use melyth_action_values::document::property_owner_part_record::PropertyOwner;
use melyth_action_values::io::export::custom_property::{CustomProperty, CustomType, CustomValue, DataBlockType};
use melyth_actions::data::DataAction;

use crate::popup::form_rows::{FormButton, FormOption, FormRow, FormSpec};
use crate::popup::popup_reply::PickedValue;

const DIALOG_TITLE: &str = "Edit Property";
const VALUE_DIALOG_TITLE: &str = "Edit Property Value";
const DIALOG_WIDTH_POINTS: f32 = 320.0;
const TYPE_KEY: &str = "custom_property.type";
const NAME_KEY: &str = "custom_property.name";
const LENGTH_KEY: &str = "custom_property.array_length";
const DEFAULT_PREFIX: &str = "custom_property.default.";
const MINIMUM_KEY: &str = "custom_property.min";
const MAXIMUM_KEY: &str = "custom_property.max";
const SOFT_LIMITS_KEY: &str = "custom_property.use_soft_limits";
const SOFT_MINIMUM_KEY: &str = "custom_property.soft_min";
const SOFT_MAXIMUM_KEY: &str = "custom_property.soft_max";
const STEP_KEY: &str = "custom_property.step";
const PRECISION_KEY: &str = "custom_property.precision";
const SUBTYPE_KEY: &str = "custom_property.subtype";
const BLOCK_TYPE_KEY: &str = "custom_property.id_type";
const DESCRIPTION_KEY: &str = "custom_property.description";
const VALUE_KEY: &str = "custom_property.eval_string";
const OVERRIDABLE_KEY: &str = "custom_property.is_overridable_library";
const CANCEL_KEY: &str = "custom_property.cancel";
const CONFIRM_KEY: &str = "custom_property.confirm";
const PLAIN_SUBTYPE: &str = "NONE";
const LONGEST_ARRAY: usize = 32;
const HIGHEST_PRECISION: u8 = 8;
const REAL_STEP: f64 = 0.1;
const LOWEST_REAL_STEP: f64 = 0.001;
const CUSTOM_TYPES: [(CustomType, &str, &str); 9] = [
    (CustomType::Float, "FLOAT", "Float"),
    (CustomType::FloatArray, "FLOAT_ARRAY", "Float Array"),
    (CustomType::Int, "INT", "Integer"),
    (CustomType::IntArray, "INT_ARRAY", "Integer Array"),
    (CustomType::Bool, "BOOL", "Boolean"),
    (CustomType::BoolArray, "BOOL_ARRAY", "Boolean Array"),
    (CustomType::String, "STRING", "String"),
    (CustomType::DataBlock, "DATA_BLOCK", "Data-Block"),
    (CustomType::Python, "PYTHON", "Python"),
];
const NUMBER_SUBTYPES: [(&str, &str); 9] = [
    (PLAIN_SUBTYPE, "Plain Data"),
    ("PIXEL", "Pixel"),
    ("PERCENTAGE", "Percentage"),
    ("FACTOR", "Factor"),
    ("ANGLE", "Angle"),
    ("TIME_ABSOLUTE", "Time"),
    ("DISTANCE", "Distance"),
    ("POWER", "Power"),
    ("TEMPERATURE", "Temperature"),
];
const VECTOR_SUBTYPES: [(&str, &str); 11] = [
    (PLAIN_SUBTYPE, "Plain Data"),
    ("COLOR", "Linear Color"),
    ("COLOR_GAMMA", "Gamma-Corrected Color"),
    ("TRANSLATION", "Translation"),
    ("DIRECTION", "Direction"),
    ("VELOCITY", "Velocity"),
    ("ACCELERATION", "Acceleration"),
    ("EULER", "Euler Angles"),
    ("QUATERNION", "Quaternion Rotation"),
    ("AXISANGLE", "Axis-Angle"),
    ("XYZ", "XYZ"),
];
const BLOCK_TYPES: [(DataBlockType, &str); 3] =
    [(DataBlockType::Object, "OBJECT"), (DataBlockType::Mesh, "MESH"), (DataBlockType::Collection, "COLLECTION")];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomPropertyAnswer {
    Cancel,
    Confirm,
}

impl CustomPropertyAnswer {
    pub fn of_control(control_id: &str) -> Option<CustomPropertyAnswer> {
        match control_id {
            CANCEL_KEY => Some(Self::Cancel),
            CONFIRM_KEY => Some(Self::Confirm),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomPropertyDraft {
    owner: PropertyOwner,
    name: String,
    edit: CustomPropertyEdit,
    only_value: bool,
}

struct NumberField {
    key: &'static str,
    label: &'static str,
    number: f64,
    limits: (Option<f64>, Option<f64>),
    enabled: bool,
}

fn is_array(property_type: CustomType) -> bool {
    matches!(property_type, CustomType::FloatArray | CustomType::IntArray | CustomType::BoolArray)
}

fn converted_default(held: Option<&CustomValue>, to: CustomType, length: usize) -> Option<CustomValue> {
    let numbers = held.map(CustomValue::numbers).unwrap_or_default();
    let first = numbers.first().copied().unwrap_or(0.0);
    let padded = || numbers.iter().copied().chain(std::iter::repeat(0.0)).take(length);

    Some(match to {
        CustomType::Float => CustomValue::Float(first),
        CustomType::Int => CustomValue::Int(first.round() as i64),
        CustomType::Bool => CustomValue::Bool(first != 0.0),
        CustomType::FloatArray => CustomValue::FloatArray(padded().collect()),
        CustomType::IntArray => CustomValue::IntArray(padded().map(|number| number.round() as i64).collect()),
        CustomType::BoolArray => CustomValue::BoolArray(padded().map(|number| number != 0.0).collect()),
        CustomType::String => match held {
            Some(CustomValue::String(text)) => CustomValue::String(text.clone()),
            _ => CustomValue::String(String::new()),
        },
        CustomType::DataBlock | CustomType::Python => return None,
    })
}

fn choice_row<'option>(
    key: &str,
    label: &str,
    options: impl Iterator<Item = (&'option str, &'option str)>,
    current: &str,
) -> FormRow {
    FormRow::Choice {
        key: key.to_owned(),
        label: Some(label.to_owned()),
        options: options
            .map(|(identifier, label)| FormOption {
                identifier: identifier.to_owned(),
                label: label.to_owned(),
                enabled: true,
            })
            .collect(),
        current: current.to_owned(),
        segmented: false,
        enabled: true,
    }
}

fn text_row(key: String, label: &str, text: &str) -> FormRow {
    FormRow::TextField {
        key,
        label: Some(label.to_owned()),
        text: text.to_owned(),
        placeholder: None,
        enabled: true,
        focused: false,
        submits: None,
    }
}

fn toggle_row(key: String, label: &str, on: bool) -> FormRow {
    FormRow::Toggle { key, label: label.to_owned(), on, enabled: true, arrives: None }
}

fn closing_button(key: &str, label: &str) -> FormButton {
    FormButton {
        key: key.to_owned(),
        label: label.to_owned(),
        enabled: true,
        default: key == CONFIRM_KEY,
        closes: true,
        disabled_while: None,
    }
}

fn closing_row() -> FormRow {
    FormRow::Buttons { buttons: vec![closing_button(CANCEL_KEY, "Cancel"), closing_button(CONFIRM_KEY, "OK")] }
}

fn ordered(low: &mut f64, high: &mut f64) {
    if *low > *high {
        std::mem::swap(low, high);
    }
}

impl CustomPropertyDraft {
    pub fn of(owner: PropertyOwner, property: &CustomProperty) -> CustomPropertyDraft {
        let mut edit = CustomPropertyEdit::editing(property);

        if edit.default.is_none() {
            edit.default = converted_default(None, edit.property_type, edit.array_length);
        }

        CustomPropertyDraft { owner, name: property.name.clone(), edit, only_value: false }
    }

    pub fn of_value(owner: PropertyOwner, property: &CustomProperty) -> CustomPropertyDraft {
        let edit = CustomPropertyEdit { property_type: CustomType::Python, ..CustomPropertyEdit::editing(property) };

        CustomPropertyDraft { owner, name: property.name.clone(), edit, only_value: true }
    }

    pub fn action(&self) -> DataAction {
        DataAction::EditCustomProperty { owner: self.owner, name: self.name.clone(), edit: self.edit.clone() }
    }

    fn subtypes(&self) -> &'static [(&'static str, &'static str)] {
        match self.edit.property_type {
            CustomType::Float => &NUMBER_SUBTYPES,
            CustomType::FloatArray => &VECTOR_SUBTYPES,
            _ => &[],
        }
    }

    fn number_row(&self, field: NumberField) -> FormRow {
        let whole = self.edit.property_type.is_whole();

        FormRow::Number {
            key: field.key.to_owned(),
            label: field.label.to_owned(),
            number: field.number,
            step: if whole { 1.0 } else { REAL_STEP },
            minimum: field.limits.0,
            maximum: field.limits.1,
            integer: whole,
            precision: if whole { 0 } else { self.edit.precision },
            enabled: field.enabled,
            arrives: None,
        }
    }

    fn count_row(&self, key: &str, label: &str, count: usize, limits: (usize, usize)) -> FormRow {
        FormRow::Number {
            key: key.to_owned(),
            label: label.to_owned(),
            number: count as f64,
            step: 1.0,
            minimum: Some(limits.0 as f64),
            maximum: Some(limits.1 as f64),
            integer: true,
            precision: 0,
            enabled: true,
            arrives: None,
        }
    }

    fn default_rows(&self) -> Vec<FormRow> {
        let whole = self.edit.property_type.is_whole();
        let key = |index: usize| format!("{DEFAULT_PREFIX}{index}");
        let label = |index: usize| if index == 0 { "Default" } else { " " };

        match &self.edit.default {
            Some(CustomValue::String(text)) => vec![text_row(key(0), label(0), text)],
            Some(CustomValue::Bool(flag)) => vec![toggle_row(key(0), label(0), *flag)],
            Some(CustomValue::BoolArray(flags)) => {
                flags.iter().enumerate().map(|(index, flag)| toggle_row(key(index), label(index), *flag)).collect()
            }
            Some(CustomValue::DataBlock(_) | CustomValue::Dictionary(_) | CustomValue::Dictionaries(_)) | None => {
                Vec::new()
            }
            Some(numeric) => numeric
                .numbers()
                .into_iter()
                .enumerate()
                .map(|(index, number)| FormRow::Number {
                    key: key(index),
                    label: label(index).to_owned(),
                    number,
                    step: if whole { 1.0 } else { REAL_STEP },
                    minimum: None,
                    maximum: None,
                    integer: whole,
                    precision: if whole { 0 } else { self.edit.precision },
                    enabled: true,
                    arrives: None,
                })
                .collect(),
        }
    }

    fn limit_rows(&self) -> Vec<FormRow> {
        let edit = &self.edit;
        let whole = edit.property_type.is_whole();
        let free = (None, None);
        let field =
            |key, label, number, enabled| self.number_row(NumberField { key, label, number, limits: free, enabled });
        let lowest_step = if whole { 1.0 } else { LOWEST_REAL_STEP };

        let mut rows = vec![
            field(MINIMUM_KEY, "Min", edit.min, true),
            field(MAXIMUM_KEY, "Max", edit.max, true),
            toggle_row(SOFT_LIMITS_KEY.to_owned(), "Soft Limits", edit.use_soft_limits),
            field(SOFT_MINIMUM_KEY, "Soft Min", edit.soft_min, edit.use_soft_limits),
            field(SOFT_MAXIMUM_KEY, "Max", edit.soft_max, edit.use_soft_limits),
            self.number_row(NumberField {
                key: STEP_KEY,
                label: "Step",
                number: edit.step.unwrap_or(if whole { 1.0 } else { REAL_STEP }),
                limits: (Some(lowest_step), None),
                enabled: true,
            }),
        ];

        if !whole {
            let precision = usize::from(edit.precision);

            rows.push(self.count_row(PRECISION_KEY, "Precision", precision, (0, usize::from(HIGHEST_PRECISION))));
            rows.push(choice_row(SUBTYPE_KEY, "Subtype", self.subtypes().iter().copied(), &edit.subtype));
        }

        rows
    }

    fn value_form(&self) -> FormSpec {
        let rows = vec![text_row(VALUE_KEY.to_owned(), "Value", &self.edit.eval_string), closing_row()];

        FormSpec { title: Some(VALUE_DIALOG_TITLE.to_owned()), rows, width_points: Some(DIALOG_WIDTH_POINTS) }
    }

    pub fn form(&self) -> FormSpec {
        if self.only_value {
            return self.value_form();
        }

        let edit = &self.edit;
        let type_word =
            CUSTOM_TYPES.iter().find(|(listed, ..)| *listed == edit.property_type).map_or("", |(_, word, _)| *word);
        let mut rows = vec![
            choice_row(TYPE_KEY, "Type", CUSTOM_TYPES.iter().map(|(_, word, label)| (*word, *label)), type_word),
            text_row(NAME_KEY.to_owned(), "Property Name", &edit.property_name),
        ];

        if is_array(edit.property_type) {
            rows.push(self.count_row(LENGTH_KEY, "Array Length", edit.array_length, (1, LONGEST_ARRAY)));
        }

        rows.extend(self.default_rows());

        if edit.property_type.is_number() {
            rows.extend(self.limit_rows());
        }

        if edit.property_type == CustomType::DataBlock {
            let chosen = edit.id_type.unwrap_or(DataBlockType::Object);
            let word = BLOCK_TYPES.iter().find(|(listed, _)| *listed == chosen).map_or("", |(_, word)| *word);
            let options = BLOCK_TYPES.iter().map(|(listed, word)| (*word, listed.title()));

            rows.push(choice_row(BLOCK_TYPE_KEY, "ID Type", options, word));
        }

        rows.push(match edit.property_type {
            CustomType::Python => text_row(VALUE_KEY.to_owned(), "Value", &edit.eval_string),
            _ => text_row(DESCRIPTION_KEY.to_owned(), "Description", &edit.description),
        });
        rows.push(toggle_row(OVERRIDABLE_KEY.to_owned(), "Library Overridable", edit.is_overridable_library));
        rows.push(closing_row());

        FormSpec { title: Some(DIALOG_TITLE.to_owned()), rows, width_points: Some(DIALOG_WIDTH_POINTS) }
    }

    fn adopt_type(&mut self, word: &str) -> Option<()> {
        let (property_type, ..) = *CUSTOM_TYPES.iter().find(|(_, listed, _)| *listed == word)?;
        let edit = &mut self.edit;

        edit.default = converted_default(edit.default.as_ref(), property_type, edit.array_length);
        edit.property_type = property_type;
        edit.subtype = PLAIN_SUBTYPE.to_owned();

        if property_type.is_whole() {
            edit.step = Some(edit.step.unwrap_or(1.0).round().max(1.0));
        }

        Some(())
    }

    fn adopt_default(&mut self, index: usize, picked: &PickedValue) -> Option<()> {
        match (self.edit.default.as_mut()?, picked) {
            (CustomValue::Float(real), PickedValue::Number(number)) => *real = *number,
            (CustomValue::Int(whole), PickedValue::Number(number)) => *whole = number.round() as i64,
            (CustomValue::FloatArray(reals), PickedValue::Number(number)) => *reals.get_mut(index)? = *number,
            (CustomValue::IntArray(wholes), PickedValue::Number(number)) => {
                *wholes.get_mut(index)? = number.round() as i64;
            }
            (CustomValue::Bool(flag), PickedValue::Flag(on)) => *flag = *on,
            (CustomValue::BoolArray(flags), PickedValue::Flag(on)) => *flags.get_mut(index)? = *on,
            (CustomValue::String(text), PickedValue::Text(typed)) => text.clone_from(typed),
            _ => return None,
        }

        Some(())
    }

    fn adopt_number(&mut self, control_id: &str, number: f64) -> Option<()> {
        let edit = &mut self.edit;

        match control_id {
            LENGTH_KEY => {
                edit.array_length = (number.round().max(1.0) as usize).min(LONGEST_ARRAY);
                edit.default = converted_default(edit.default.as_ref(), edit.property_type, edit.array_length);
            }
            MINIMUM_KEY => edit.min = number,
            MAXIMUM_KEY => edit.max = number,
            SOFT_MINIMUM_KEY => edit.soft_min = number,
            SOFT_MAXIMUM_KEY => edit.soft_max = number,
            STEP_KEY => edit.step = Some(number),
            PRECISION_KEY => edit.precision = number.round().clamp(0.0, f64::from(HIGHEST_PRECISION)) as u8,
            _ => return None,
        }

        ordered(&mut edit.min, &mut edit.max);

        if edit.use_soft_limits {
            ordered(&mut edit.soft_min, &mut edit.soft_max);
            edit.soft_min = edit.soft_min.max(edit.min);
            edit.soft_max = edit.soft_max.min(edit.max);
        }

        Some(())
    }

    fn adopt_pick(&mut self, control_id: &str, picked: &PickedValue) -> Option<()> {
        if let Some(index) = control_id.strip_prefix(DEFAULT_PREFIX) {
            return self.adopt_default(index.parse().ok()?, picked);
        }

        match (control_id, picked) {
            (TYPE_KEY, PickedValue::Choice(word)) => return self.adopt_type(word),
            (_, PickedValue::Number(number)) => return self.adopt_number(control_id, *number),
            (NAME_KEY, PickedValue::Text(text)) => self.edit.property_name.clone_from(text),
            (DESCRIPTION_KEY, PickedValue::Text(text)) => self.edit.description.clone_from(text),
            (VALUE_KEY, PickedValue::Text(text)) => self.edit.eval_string.clone_from(text),
            (OVERRIDABLE_KEY, PickedValue::Flag(on)) => self.edit.is_overridable_library = *on,
            (SOFT_LIMITS_KEY, PickedValue::Flag(on)) => self.edit.use_soft_limits = *on,
            (SUBTYPE_KEY, PickedValue::Choice(word)) => self.edit.subtype.clone_from(word),
            (BLOCK_TYPE_KEY, PickedValue::Choice(word)) => {
                self.edit.id_type = Some(BLOCK_TYPES.iter().find(|(_, listed)| listed == word)?.0);
            }
            _ => return None,
        }

        Some(())
    }

    pub fn adopted(&mut self, control_id: &str, picked: &PickedValue) -> bool {
        self.adopt_pick(control_id, picked).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::document::part::id::PartId;

    fn draft_of(held: CustomValue) -> CustomPropertyDraft {
        let property = CustomProperty { name: "fade".to_owned(), value: held, settings: None };

        CustomPropertyDraft::of(PropertyOwner::Object(PartId(1)), &property)
    }

    fn keys_of(draft: &CustomPropertyDraft) -> Vec<String> {
        draft.form().rows.iter().filter_map(FormRow::key).map(str::to_owned).collect()
    }

    fn shows(draft: &CustomPropertyDraft, key: &str) -> bool {
        keys_of(draft).iter().any(|found| found == key)
    }

    #[test]
    fn each_type_shows_only_its_own_settings() {
        let real = draft_of(CustomValue::Float(1.0));
        let whole = draft_of(CustomValue::Int(1));
        let text = draft_of(CustomValue::String("hero".to_owned()));

        assert!(shows(&real, SUBTYPE_KEY) && shows(&real, PRECISION_KEY));
        assert!(shows(&whole, STEP_KEY) && !shows(&whole, PRECISION_KEY));
        assert!(!shows(&text, MINIMUM_KEY) && shows(&text, DESCRIPTION_KEY));
    }

    #[test]
    fn a_new_type_carries_the_default_over_and_drops_the_subtype() {
        let mut draft = draft_of(CustomValue::Float(1.0));

        draft.edit.default = Some(CustomValue::Float(2.6));
        draft.edit.subtype = "FACTOR".to_owned();

        assert!(draft.adopted(TYPE_KEY, &PickedValue::Choice("INT".to_owned())));
        assert_eq!(draft.edit.default, Some(CustomValue::Int(3)));
        assert_eq!(draft.edit.subtype, PLAIN_SUBTYPE);
    }

    #[test]
    fn a_longer_array_has_one_default_per_element() {
        let mut draft = draft_of(CustomValue::FloatArray(vec![1.0, 2.0]));

        assert!(draft.adopted(LENGTH_KEY, &PickedValue::Number(4.0)));
        assert!(shows(&draft, "custom_property.default.3") && !shows(&draft, "custom_property.default.4"));
    }

    #[test]
    fn a_python_value_is_edited_as_text_and_the_overridable_flag_is_kept() {
        let mut draft = draft_of(CustomValue::Float(1.0));

        assert!(!shows(&draft, VALUE_KEY) && shows(&draft, OVERRIDABLE_KEY));
        assert!(draft.adopted(TYPE_KEY, &PickedValue::Choice("PYTHON".to_owned())));
        assert!(shows(&draft, VALUE_KEY) && !shows(&draft, DESCRIPTION_KEY) && !shows(&draft, MINIMUM_KEY));
        assert!(draft.adopted(VALUE_KEY, &PickedValue::Text("{\"a\": 1}".to_owned())));
        assert!(draft.adopted(OVERRIDABLE_KEY, &PickedValue::Flag(true)));
        assert_eq!(draft.edit.eval_string, "{\"a\": 1}");
        assert!(draft.edit.is_overridable_library);
    }

    #[test]
    fn the_value_dialog_shows_only_the_value() {
        let property = CustomProperty { name: "fade".to_owned(), value: CustomValue::Int(3), settings: None };
        let draft = CustomPropertyDraft::of_value(PropertyOwner::Object(PartId(1)), &property);

        assert_eq!(keys_of(&draft).first().map(String::as_str), Some(VALUE_KEY));
        assert!(!shows(&draft, TYPE_KEY) && !shows(&draft, OVERRIDABLE_KEY));
        assert_eq!(draft.edit.property_type, CustomType::Python);
    }

    #[test]
    fn a_reversed_range_is_swapped() {
        let mut draft = draft_of(CustomValue::Float(1.0));

        draft.edit.min = 0.0;
        draft.edit.max = 1.0;

        assert!(draft.adopted(MINIMUM_KEY, &PickedValue::Number(5.0)));
        assert_eq!((draft.edit.min, draft.edit.max), (1.0, 5.0));
    }
}
