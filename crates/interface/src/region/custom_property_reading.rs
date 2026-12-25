use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::document::property_owner_part_record::PropertyOwner;
use melyth_action_values::io::export::custom_property::{
    CustomProperty, CustomPropertySettings, CustomValue, DataBlockReference, DataBlockType,
};
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl, SoftRange};

use crate::panels::custom_property_content::{CustomPropertiesContent, CustomPropertyContent, CustomPropertyShape};
use crate::panels::custom_property_rows::path_of_choice;
use crate::panels::property_definitions::display_unit_token;
use crate::region::custom_property_owners::{owner_text, parse_owner};
use crate::region::live_property::LiveProperty;

const PATH_PREFIX: &str = "custom_property.";
const NAME_MARK: char = ':';
const ELEMENT_MARK: char = '@';
const LONGEST_SHOWN_ARRAY: usize = 8;
const NO_DATA_BLOCK: &str = "";
const NO_UNIT: &str = "NONE";

#[derive(Clone, Debug, PartialEq)]
pub struct CustomPropertyPath {
    pub owner: PropertyOwner,
    pub name: String,
    element: Option<usize>,
}

impl CustomPropertyPath {
    pub fn parse(path: &str) -> Option<CustomPropertyPath> {
        let (owner, name) = path.strip_prefix(PATH_PREFIX)?.split_once(NAME_MARK)?;
        let (owner, element) = match owner.split_once(ELEMENT_MARK) {
            Some((owner, element)) => (owner, Some(element.parse().ok()?)),
            None => (owner, None),
        };

        Some(CustomPropertyPath { owner: parse_owner(owner)?, name: name.to_owned(), element })
    }

    pub fn property<'engine>(&self, engine: &'engine dyn SnapshotReads) -> Option<&'engine CustomProperty> {
        engine.owned_custom_properties(self.owner).iter().find(|property| property.name == self.name)
    }
}

fn owner_path(owner: PropertyOwner) -> String {
    format!("{PATH_PREFIX}{}", owner_text(owner))
}

fn property_path(owner: PropertyOwner, name: &str) -> String {
    format!("{}{NAME_MARK}{name}", owner_path(owner))
}

fn element_path(owner: PropertyOwner, element: usize, name: &str) -> String {
    format!("{}{ELEMENT_MARK}{element}{NAME_MARK}{name}", owner_path(owner))
}

fn unit_of(subtype: &str) -> Option<String> {
    let unit = match subtype {
        "ANGLE" | "EULER" => "ROTATION",
        "DISTANCE" | "TRANSLATION" => "LENGTH",
        "TIME_ABSOLUTE" | "POWER" | "TEMPERATURE" | "VELOCITY" | "ACCELERATION" => subtype,
        _ => NO_UNIT,
    };

    display_unit_token(subtype, unit)
}

fn number_control(settings: &CustomPropertySettings, precision: u8) -> PropertyControl {
    let unit = unit_of(&settings.subtype);

    if matches!(settings.subtype.as_str(), "FACTOR" | "PERCENTAGE") {
        return PropertyControl::Slider { minimum: settings.soft_min, maximum: settings.soft_max, precision, unit };
    }

    PropertyControl::Number {
        minimum: settings.min,
        maximum: settings.max,
        step: settings.step,
        precision,
        unit,
        soft_range: Some(SoftRange { minimum: settings.soft_min, maximum: settings.soft_max }),
    }
}

fn array_control(settings: &CustomPropertySettings, length: usize, precision: u8) -> PropertyControl {
    if settings.subtype.starts_with("COLOR") && (3..=4).contains(&length) {
        return PropertyControl::Colour { has_alpha: length == 4 };
    }

    PropertyControl::Vector {
        length: u8::try_from(length).unwrap_or(u8::MAX),
        minimum: settings.soft_min,
        maximum: settings.soft_max,
        precision,
        unit: unit_of(&settings.subtype),
    }
}

fn block_kind_of(id_type: DataBlockType) -> DataBlockKind {
    match id_type {
        DataBlockType::Object => DataBlockKind::Object,
        DataBlockType::Mesh => DataBlockKind::Mesh,
        DataBlockType::Collection => DataBlockKind::Collection,
    }
}

fn pointed_type_of(property: &CustomProperty) -> DataBlockType {
    let held = match &property.value {
        CustomValue::DataBlock(reference) => reference.map(|found| found.id_type),
        _ => None,
    };

    held.or(property.settings().id_type).unwrap_or(DataBlockType::Object)
}

fn data_block_control(engine: &dyn SnapshotReads, id_type: DataBlockType) -> PropertyControl {
    let option = |identifier: String, label: String| ChoiceOption {
        identifier,
        label,
        icon: None,
        tooltip: None,
        arrives: None,
    };
    let rows = engine.data_block_rows(block_kind_of(id_type));
    let listed = rows.iter().map(|row| option(row.id.to_string(), row.name.clone()));
    let options = [option(NO_DATA_BLOCK.to_owned(), "None".to_owned())].into_iter().chain(listed).collect();

    PropertyControl::Choice { options, expanded: false }
}

fn control_of(engine: &dyn SnapshotReads, property: &CustomProperty) -> PropertyControl {
    let settings = property.settings();

    match &property.value {
        CustomValue::Float(_) => number_control(&settings, settings.precision),
        CustomValue::Int(_) => number_control(&settings, 0),
        CustomValue::Bool(_) | CustomValue::BoolArray(_) => PropertyControl::Toggle,
        CustomValue::String(_) | CustomValue::Dictionary(_) | CustomValue::Dictionaries(_) => PropertyControl::Text,
        CustomValue::FloatArray(numbers) => array_control(&settings, numbers.len(), settings.precision),
        CustomValue::IntArray(numbers) => array_control(&settings, numbers.len(), 0),
        CustomValue::DataBlock(_) => data_block_control(engine, pointed_type_of(property)),
    }
}

fn shape_of(engine: &dyn SnapshotReads, owner: PropertyOwner, property: &CustomProperty) -> CustomPropertyShape {
    if property.value.array_length() >= LONGEST_SHOWN_ARRAY {
        return CustomPropertyShape::EditedText;
    }

    match &property.value {
        CustomValue::BoolArray(flags) => CustomPropertyShape::Flags(
            (0..flags.len()).map(|element| element_path(owner, element, &property.name)).collect(),
        ),
        CustomValue::Dictionary(_) | CustomValue::Dictionaries(_) => CustomPropertyShape::EditedText,
        _ => CustomPropertyShape::Single(control_of(engine, property)),
    }
}

pub fn custom_properties_content(
    engine: &dyn SnapshotReads,
    owners: Vec<(&'static str, PropertyOwner)>,
) -> Vec<CustomPropertiesContent> {
    owners
        .into_iter()
        .map(|(member, owner)| {
            let mut held: Vec<&CustomProperty> = engine.owned_custom_properties(owner).iter().collect();

            held.sort_by(|first, second| first.name.cmp(&second.name));

            CustomPropertiesContent {
                member,
                owner: owner_path(owner),
                properties: held
                    .into_iter()
                    .map(|property| CustomPropertyContent {
                        path: property_path(owner, &property.name),
                        name: property.name.clone(),
                        shape: shape_of(engine, owner, property),
                    })
                    .collect(),
            }
        })
        .collect()
}

fn shown_of(held: &CustomValue, element: Option<usize>) -> ShownValue {
    match held {
        CustomValue::Float(real) => ShownValue::Real(*real),
        CustomValue::Int(whole) => ShownValue::Whole(*whole),
        CustomValue::Bool(flag) => ShownValue::Flag(*flag),
        CustomValue::String(text) => ShownValue::Text(text.clone()),
        CustomValue::FloatArray(reals) => ShownValue::Reals(reals.clone()),
        CustomValue::IntArray(wholes) => ShownValue::Reals(wholes.iter().map(|whole| *whole as f64).collect()),
        CustomValue::BoolArray(flags) => match element.and_then(|index| flags.get(index)) {
            Some(flag) => ShownValue::Flag(*flag),
            None => ShownValue::Flags(flags.clone()),
        },
        CustomValue::Dictionary(_) | CustomValue::Dictionaries(_) => ShownValue::Text(held.display_text()),
        CustomValue::DataBlock(reference) => {
            ShownValue::Choice(reference.map_or_else(|| NO_DATA_BLOCK.to_owned(), |found| found.id.to_string()))
        }
    }
}

pub fn custom_property_reading(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    let path = CustomPropertyPath::parse(path)?;
    let property = path.property(engine)?;

    Some(LiveProperty {
        value: shown_of(&property.value, path.element),
        control: Some(control_of(engine, property)),
        settable: true,
        arrives: None,
    })
}

fn picked_data_block(id_type: DataBlockType, identifier: &str) -> Option<CustomValue> {
    if identifier == NO_DATA_BLOCK {
        return Some(CustomValue::DataBlock(None));
    }

    let id = identifier.parse().ok()?;

    Some(CustomValue::DataBlock(Some(DataBlockReference { id_type, id })))
}

fn edited_value(property: &CustomProperty, element: Option<usize>, shown: &ShownValue) -> Option<CustomValue> {
    Some(match (&property.value, shown) {
        (CustomValue::Float(_), ShownValue::Real(real)) => CustomValue::Float(*real),
        (CustomValue::Float(_), ShownValue::Whole(whole)) => CustomValue::Float(*whole as f64),
        (CustomValue::Int(_), ShownValue::Whole(whole)) => CustomValue::Int(*whole),
        (CustomValue::Int(_), ShownValue::Real(real)) => CustomValue::Int(real.round() as i64),
        (CustomValue::Bool(_), ShownValue::Flag(flag)) => CustomValue::Bool(*flag),
        (CustomValue::String(_), ShownValue::Text(text)) => CustomValue::String(text.clone()),
        (CustomValue::FloatArray(_), ShownValue::Reals(reals)) => CustomValue::FloatArray(reals.clone()),
        (CustomValue::IntArray(_), ShownValue::Reals(reals)) => {
            CustomValue::IntArray(reals.iter().map(|real| real.round() as i64).collect())
        }
        (CustomValue::BoolArray(flags), ShownValue::Flag(flag)) => {
            let mut flags = flags.clone();

            *flags.get_mut(element?)? = *flag;

            CustomValue::BoolArray(flags)
        }
        (CustomValue::DataBlock(_), ShownValue::Choice(identifier) | ShownValue::Text(identifier)) => {
            return picked_data_block(pointed_type_of(property), identifier);
        }
        _ => return None,
    })
}

pub fn custom_property_request(
    engine: &dyn SnapshotReads,
    path: &str,
    shown: &ShownValue,
    gesture: Option<u64>,
) -> Option<Action> {
    let path = CustomPropertyPath::parse(path)?;
    let to = edited_value(path.property(engine)?, path.element, shown)?;

    Some(Action::Data(DataAction::SetCustomProperty { owner: path.owner, name: path.name, to, gesture }))
}

pub fn custom_property_operator_request(operator: OperatorId, choice: &OperatorChoice) -> Option<Action> {
    let path = path_of_choice(choice)?;

    match operator {
        OperatorId::WM_PROPERTIES_ADD => {
            let owner = parse_owner(path.strip_prefix(PATH_PREFIX)?)?;

            Some(Action::Data(DataAction::AddCustomProperty { owner }))
        }
        OperatorId::WM_PROPERTIES_REMOVE => {
            let CustomPropertyPath { owner, name, .. } = CustomPropertyPath::parse(path)?;

            Some(Action::Data(DataAction::RemoveCustomProperty { owner, name }))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::custom_property_rows::choice_of_path;
    use melyth_action_values::document::mesh_id::MeshId;
    use melyth_action_values::io::export::custom_property::CustomDictionary;

    const OWNER: PropertyOwner = PropertyOwner::Mesh(MeshId(4));

    fn property_of(held: CustomValue) -> CustomProperty {
        CustomProperty { name: "fade".to_owned(), value: held, settings: None }
    }

    #[test]
    fn a_name_with_marks_in_it_reads_back_from_its_path() {
        for name in ["fade", "a.b:c@d", "quoted \"name\""] {
            let whole = CustomPropertyPath::parse(&property_path(OWNER, name));
            let element = CustomPropertyPath::parse(&element_path(OWNER, 2, name));

            assert_eq!(whole, Some(CustomPropertyPath { owner: OWNER, name: name.to_owned(), element: None }));
            assert_eq!(element, Some(CustomPropertyPath { owner: OWNER, name: name.to_owned(), element: Some(2) }));
        }

        assert_eq!(CustomPropertyPath::parse("scene.name"), None);
    }

    #[test]
    fn an_edit_keeps_the_type_the_property_holds() {
        let whole = edited_value(&property_of(CustomValue::Int(1)), None, &ShownValue::Real(2.6));
        let flags = property_of(CustomValue::BoolArray(vec![false, false]));

        assert_eq!(whole, Some(CustomValue::Int(3)));
        assert_eq!(
            edited_value(&flags, Some(1), &ShownValue::Flag(true)),
            Some(CustomValue::BoolArray(vec![false, true]))
        );
        assert_eq!(edited_value(&flags, Some(2), &ShownValue::Flag(true)), None);
        assert_eq!(edited_value(&property_of(CustomValue::Bool(true)), None, &ShownValue::Real(1.0)), None);
    }

    #[test]
    fn a_dictionary_is_shown_as_text_and_never_typed_over() {
        let property = property_of(CustomValue::Dictionary(CustomDictionary { entries: Vec::new() }));

        assert!(matches!(shown_of(&property.value, None), ShownValue::Text(_)));
        assert_eq!(edited_value(&property, None, &ShownValue::Text("{}".to_owned())), None);
    }

    #[test]
    fn a_data_block_property_takes_an_identifier_or_none() {
        let property = property_of(CustomValue::DataBlock(None));
        let picked = DataBlockReference { id_type: DataBlockType::Object, id: 7 };

        assert_eq!(
            edited_value(&property, None, &ShownValue::Choice("7".to_owned())),
            Some(CustomValue::DataBlock(Some(picked)))
        );
        assert_eq!(
            edited_value(&property, None, &ShownValue::Choice(String::new())),
            Some(CustomValue::DataBlock(None))
        );
    }

    #[test]
    fn add_and_remove_name_their_owner() {
        let add = custom_property_operator_request(OperatorId::WM_PROPERTIES_ADD, &choice_of_path(&owner_path(OWNER)));
        let remove = custom_property_operator_request(
            OperatorId::WM_PROPERTIES_REMOVE,
            &choice_of_path(&property_path(OWNER, "fade")),
        );

        assert!(matches!(add, Some(Action::Data(DataAction::AddCustomProperty { owner: OWNER }))));
        assert!(
            matches!(remove, Some(Action::Data(DataAction::RemoveCustomProperty { owner: OWNER, name })) if name == "fade")
        );
    }
}
