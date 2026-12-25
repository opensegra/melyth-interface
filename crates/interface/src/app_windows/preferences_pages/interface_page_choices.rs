use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::app_windows::preferences_pages::interface_page::{COLOUR_PICKERS, FACTOR_DISPLAYS, HEADER_POSITIONS};

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct InterfacePageChoice {
    pub id: String,
    pub title: String,
}

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct InterfacePageChoices {
    pub colour_pickers: Vec<InterfacePageChoice>,
    pub header_positions: Vec<InterfacePageChoice>,
    pub factor_displays: Vec<InterfacePageChoice>,
}

pub fn interface_page_choices() -> InterfacePageChoices {
    InterfacePageChoices {
        colour_pickers: listed(&COLOUR_PICKERS),
        header_positions: listed(&HEADER_POSITIONS),
        factor_displays: listed(&FACTOR_DISPLAYS),
    }
}

fn listed(rows: &[(&str, &str)]) -> Vec<InterfacePageChoice> {
    rows.iter().map(|(id, title)| InterfacePageChoice { id: (*id).to_owned(), title: (*title).to_owned() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_interface_page_offers_the_choices_the_reference_offers() {
        let choices = interface_page_choices();

        assert_eq!(choices.colour_pickers.len(), 5);
        assert_eq!(choices.colour_pickers[0].title, "Circle (HSV)");
        assert_eq!(choices.header_positions[0].title, "Keep Existing");
        assert_eq!(choices.factor_displays.len(), 2);
    }
}
