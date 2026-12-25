use melyth_action_values::operator_connection::OperatorId;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const CATEGORY: &str = "Properties";

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct PropertiesSearchFacts {
    pub properties_under_pointer: bool,
    pub area_key_under_pointer: Option<String>,
    pub inspector_panel_key: String,
    pub search: String,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum PropertiesSearchOperation {
    FocusSearch,
    ClearSearch,
}

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct PropertiesSearchOperator {
    pub id: String,
    pub title: String,
    pub category: String,
    pub is_available: bool,
    pub is_key_in_scope: bool,
    pub operation: PropertiesSearchOperation,
}

pub struct PropertiesSearchOperators<'facts> {
    pub tabs_key: &'facts str,
    pub facts: &'facts PropertiesSearchFacts,
}

impl PropertiesSearchOperators<'_> {
    pub fn is_under_pointer(&self) -> bool {
        if !self.facts.properties_under_pointer {
            return false;
        }

        match &self.facts.area_key_under_pointer {
            Some(area_key) => self.tabs_key == format!("{area_key}.properties"),
            None => self.tabs_key == self.facts.inspector_panel_key,
        }
    }

    pub fn all(&self) -> Vec<PropertiesSearchOperator> {
        vec![
            PropertiesSearchOperator {
                id: OperatorId::BUTTONS_START_FILTER.idname().to_owned(),
                title: "Filter".to_owned(),
                category: CATEGORY.to_owned(),
                is_available: true,
                is_key_in_scope: self.is_under_pointer(),
                operation: PropertiesSearchOperation::FocusSearch,
            },
            PropertiesSearchOperator {
                id: OperatorId::BUTTONS_CLEAR_FILTER.idname().to_owned(),
                title: "Clear Filter".to_owned(),
                category: CATEGORY.to_owned(),
                is_available: !self.facts.search.is_empty(),
                is_key_in_scope: true,
                operation: PropertiesSearchOperation::ClearSearch,
            },
        ]
    }
}
