use std::collections::HashMap;
use std::sync::OnceLock;

use melyth_action_values::grease_pencil::tool::ProportionalFalloff;
use melyth_interface_draw::layout_tree::ChoiceOption;

const ENUM_CHOICES_TABLE: &str = include_str!("../../data/interface/panels/enum_choices.tsv");
const INDEX_SEPARATOR: char = ':';

pub const FALLOFF_PROPERTY: &str = "ToolSettings.proportional_edit_falloff";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownEnumChoice {
    pub identifier: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
}

impl ShownEnumChoice {
    pub fn option(self) -> ChoiceOption {
        ChoiceOption {
            identifier: self.identifier.to_owned(),
            label: self.label.to_owned(),
            icon: (!self.icon.is_empty()).then(|| self.icon.to_owned()),
            tooltip: None,
            arrives: None,
        }
    }
}

static CHOICES_BY_PROPERTY: OnceLock<HashMap<&'static str, Vec<ShownEnumChoice>>> = OnceLock::new();

fn indexed_choices() -> HashMap<&'static str, Vec<ShownEnumChoice>> {
    let mut choices: HashMap<&'static str, Vec<ShownEnumChoice>> = HashMap::new();

    for line in ENUM_CHOICES_TABLE.lines() {
        let mut columns = line.split('\t');
        let (Some(property), Some(identifier), Some(label)) = (columns.next(), columns.next(), columns.next()) else {
            continue;
        };

        let icon = columns.next().unwrap_or("");

        choices.entry(property).or_default().push(ShownEnumChoice { identifier, label, icon });
    }

    add_typed_falloffs(choices.entry(FALLOFF_PROPERTY).or_default());

    choices
}

fn add_typed_falloffs(recorded: &mut Vec<ShownEnumChoice>) {
    for falloff in ProportionalFalloff::ALL {
        if recorded.iter().any(|choice| choice.identifier == falloff.identifier()) {
            continue;
        }

        recorded.push(ShownEnumChoice { identifier: falloff.identifier(), label: falloff.title(), icon: falloff.icon() });
    }
}

fn unindexed_property(owner_property: &str) -> String {
    match owner_property.split_once('.') {
        Some((owner, property)) => {
            let owner = owner.split_once(INDEX_SEPARATOR).map_or(owner, |(owner, _)| owner);

            format!("{owner}.{property}")
        }
        None => owner_property.to_owned(),
    }
}

pub fn enum_choices_of(owner_property: &str) -> &'static [ShownEnumChoice] {
    CHOICES_BY_PROPERTY
        .get_or_init(indexed_choices)
        .get(unindexed_property(owner_property).as_str())
        .map_or(&[], Vec::as_slice)
}

pub fn enum_options_of(owner_property: &str) -> Vec<ChoiceOption> {
    enum_choices_of(owner_property).iter().map(|choice| choice.option()).collect()
}

#[cfg(test)]
mod tests {
    use super::{FALLOFF_PROPERTY, enum_choices_of};
    use melyth_action_values::grease_pencil::tool::ProportionalFalloff;
    use melyth_foundation::names::variant_names::variant_name_or_empty;

    #[test]
    fn the_falloff_menu_lists_every_falloff_with_keep_form_after_the_recorded_ones() {
        let identifiers: Vec<&str> = enum_choices_of(FALLOFF_PROPERTY).iter().map(|choice| choice.identifier).collect();
        let typed: Vec<&str> = ProportionalFalloff::ALL.iter().map(|falloff| falloff.identifier()).collect();

        assert_eq!(identifiers, typed);
        assert_eq!(identifiers.last(), Some(&"KEEP_FORM"));
    }

    #[test]
    fn every_falloff_identifier_is_the_name_it_is_saved_as() {
        for falloff in ProportionalFalloff::ALL {
            assert_eq!(falloff.identifier(), variant_name_or_empty(&falloff));
        }
    }
}
