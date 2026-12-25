use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::popup::tooltip_colours::TooltipColourId;
use crate::popup::tooltip_words::{
    BUILT_IN_ASSET_PREFIX, DISABLED_PREFIX, ENUM_LABEL_SEPARATOR, EXPRESSION_PREFIX, LIBRARY_PREFIX, MANY_WITH_SHIFT,
    PYTHON_PREFIX, RADIANS_PREFIX, SHORTCUT_CYCLE_PREFIX, SHORTCUT_PREFIX, VALUE_PREFIX, with_full_stop, with_prefix,
};

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum TooltipFieldStyle {
    #[default]
    Normal,
    Header,
    Monospace,
    Spacer,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TooltipField {
    pub text: String,
    pub suffix: String,
    pub style: TooltipFieldStyle,
    pub colour_id: TooltipColourId,
}

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct TooltipSpec {
    pub control_id: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub tooltip_label: Option<String>,
    #[serde(default)]
    pub drawn_text: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub chosen_label: Option<String>,
    #[serde(default)]
    pub chosen_description: Option<String>,
    #[serde(default)]
    pub chooses_many: bool,
    #[serde(default)]
    pub operator_shortcut: Option<String>,
    #[serde(default)]
    pub cycle_shortcut: Option<String>,
    #[serde(default)]
    pub property_shortcut: Option<String>,
    #[serde(default)]
    pub shown_value: Option<String>,
    #[serde(default)]
    pub radians: Option<f32>,
    #[serde(default)]
    pub driver_expression: Option<String>,
    #[serde(default)]
    pub library_path: Option<String>,
    #[serde(default)]
    pub library_is_built_in: bool,
    #[serde(default)]
    pub disabled_because: Option<String>,
    #[serde(default)]
    pub python_name: Option<String>,
    #[serde(default)]
    pub shows_python: bool,
    #[serde(default)]
    pub label_only: bool,
    #[serde(default)]
    pub has_quick_tooltip: bool,
    #[serde(default)]
    pub has_dynamic_description: bool,
    #[serde(default)]
    pub avoids_the_control: bool,
    #[serde(default)]
    pub is_tall_label: bool,
    #[serde(default)]
    pub pointer_x_points: Option<f32>,
    #[serde(default)]
    pub pointer_y_points: Option<f32>,
}

fn said(text: &Option<String>) -> &str {
    text.as_deref().unwrap_or_default()
}

struct FieldList {
    fields: Vec<TooltipField>,
}

impl FieldList {
    fn new() -> Self {
        Self { fields: Vec::new() }
    }

    fn add(&mut self, text: String, style: TooltipFieldStyle, colour_id: TooltipColourId, pads: bool) {
        if pads {
            self.spacer();
        }

        self.fields.push(TooltipField { text, suffix: String::new(), style, colour_id });
    }

    fn add_with_suffix(&mut self, text: String, suffix: String, colour_id: TooltipColourId) {
        self.fields.push(TooltipField { text, suffix, style: TooltipFieldStyle::Header, colour_id });
    }

    fn spacer(&mut self) {
        self.fields.push(TooltipField {
            text: String::new(),
            suffix: String::new(),
            style: TooltipFieldStyle::Spacer,
            colour_id: TooltipColourId::Normal,
        });
    }

    fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    fn without_trailing_spacers(mut self) -> Vec<TooltipField> {
        while self.fields.last().is_some_and(|field| field.style == TooltipFieldStyle::Spacer) {
            self.fields.pop();
        }

        self.fields
    }
}

fn add_heading_fields(fields: &mut FieldList, spec: &TooltipSpec) {
    let label = said(&spec.label);
    let chosen = said(&spec.chosen_label);
    let description = said(&spec.description);

    if let Some(tooltip_label) = spec.tooltip_label.as_deref().filter(|text| !text.is_empty()) {
        fields.add(tooltip_label.to_owned(), TooltipFieldStyle::Header, TooltipColourId::Normal, false);

        if !spec.label_only {
            fields.spacer();
        }
    } else if !label.is_empty() && !spec.drawn_text.starts_with(label) && !spec.has_dynamic_description {
        if chosen.is_empty() {
            fields.add(label.to_owned(), TooltipFieldStyle::Header, TooltipColourId::Normal, false);
        } else {
            fields.add_with_suffix(
                format!("{label}{ENUM_LABEL_SEPARATOR}"),
                chosen.to_owned(),
                TooltipColourId::Normal,
            );
        }

        fields.spacer();
    }

    if !description.is_empty() {
        if !chosen.is_empty() && chosen == label {
            fields.add_with_suffix(
                format!("{description}{ENUM_LABEL_SEPARATOR}"),
                chosen.to_owned(),
                TooltipColourId::Normal,
            );
            fields.spacer();
        } else {
            fields.add(with_full_stop(description), TooltipFieldStyle::Header, TooltipColourId::Normal, false);

            if label.is_empty() {
                fields.spacer();
            }
        }

        if spec.chooses_many {
            fields.add(MANY_WITH_SHIFT.to_owned(), TooltipFieldStyle::Normal, TooltipColourId::Normal, false);
        }
    } else if !chosen.is_empty() && label.is_empty() {
        fields.add(chosen.to_owned(), TooltipFieldStyle::Header, TooltipColourId::Normal, false);
    }
}

fn add_detail_fields(fields: &mut FieldList, spec: &TooltipSpec) {
    if let Some(chosen_description) = spec.chosen_description.as_deref().filter(|text| !text.is_empty()) {
        fields.add(chosen_description.to_owned(), TooltipFieldStyle::Normal, TooltipColourId::Value, false);
    }

    if let Some(shortcut) = spec.operator_shortcut.as_deref().filter(|text| !text.is_empty()) {
        let pads = !fields.is_empty();

        fields.add(with_prefix(SHORTCUT_PREFIX, shortcut), TooltipFieldStyle::Normal, TooltipColourId::Value, pads);
    }

    if let Some(cycle) = spec.cycle_shortcut.as_deref().filter(|text| !text.is_empty()) {
        fields.add(with_prefix(SHORTCUT_CYCLE_PREFIX, cycle), TooltipFieldStyle::Normal, TooltipColourId::Value, true);
    }

    if let Some(shortcut) = spec.property_shortcut.as_deref().filter(|text| !text.is_empty()) {
        fields.add(with_prefix(SHORTCUT_PREFIX, shortcut), TooltipFieldStyle::Normal, TooltipColourId::Value, true);
    }

    if let Some(shown_value) = spec.shown_value.as_deref().filter(|text| !text.is_empty()) {
        fields.add(with_prefix(VALUE_PREFIX, shown_value), TooltipFieldStyle::Normal, TooltipColourId::Value, true);
    }

    if let Some(radians) = spec.radians {
        fields.add(
            with_prefix(RADIANS_PREFIX, &format!("{radians}")),
            TooltipFieldStyle::Normal,
            TooltipColourId::Value,
            false,
        );
    }

    if let Some(expression) = spec.driver_expression.as_deref().filter(|text| !text.is_empty()) {
        fields.add(
            with_prefix(EXPRESSION_PREFIX, expression),
            TooltipFieldStyle::Normal,
            TooltipColourId::Normal,
            false,
        );
    }

    if let Some(path) = spec.library_path.as_deref().filter(|text| !text.is_empty()) {
        let prefix = if spec.library_is_built_in { BUILT_IN_ASSET_PREFIX } else { LIBRARY_PREFIX };

        fields.add(with_prefix(prefix, path), TooltipFieldStyle::Normal, TooltipColourId::Normal, false);
    }

    if let Some(because) = spec.disabled_because.as_deref().filter(|text| !text.is_empty()) {
        fields.add(with_prefix(DISABLED_PREFIX, because), TooltipFieldStyle::Normal, TooltipColourId::Alert, false);
    }

    let python_name = spec.python_name.as_deref().filter(|text| spec.shows_python && !text.is_empty());

    if let Some(python_name) = python_name {
        fields.add(
            with_prefix(PYTHON_PREFIX, python_name),
            TooltipFieldStyle::Monospace,
            TooltipColourId::Dimmed,
            true,
        );
    }
}

pub fn tooltip_fields_of(spec: &TooltipSpec) -> Vec<TooltipField> {
    let mut fields = FieldList::new();

    add_heading_fields(&mut fields, spec);

    if spec.label_only {
        return fields.without_trailing_spacers();
    }

    add_detail_fields(&mut fields, spec);

    fields.without_trailing_spacers()
}

impl TooltipSpec {
    pub fn has_something_to_say(&self) -> bool {
        !tooltip_fields_of(self).is_empty()
    }
}
