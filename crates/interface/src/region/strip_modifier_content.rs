use melyth_action_values::document::preferences::mapping_edits::CurveMappingOwner;
use melyth_action_values::sequencer::strip::Strip;
use melyth_action_values::sequencer::strip::modifier::StripModifierSettings;
use melyth_actions::actions_sequencer::sequencer_action::SequencerAction;
use melyth_actions::actions_sequencer::sequencer_action_values::ModifierMoveDirection;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::panels::modifier_widget_keys::modifier_widget_key;
use crate::panels::properties_content::{PropertiesContent, StackEntry};
use crate::panels::stack_operator::StackVerb;
use crate::panels::strip_modifier_layouts::strip_modifier_struct;
use crate::region::melyth_region_modifier_content::{CURVE_MAPPING_PREFIX, mapping_curve_content};
use crate::region::path_key_quoting::quoted;
use crate::region::strip_tab_reading::{ACTIVE_STRIP, active_strip_of};

const STRIP_CURVE_KEY: &str = "strip_curve_";
const STRIP_BAND_KEY: &str = "strip_band_";
const STRIP_MODIFIER_OWNER: &str = "strip_modifier";

fn stack_entries(strip: &Strip) -> Vec<StackEntry> {
    strip
        .modifiers
        .iter()
        .map(|modifier| {
            let type_identifier = modifier.settings.identifier();

            StackEntry {
                name: modifier.name.clone(),
                type_identifier: type_identifier.to_owned(),
                struct_name: strip_modifier_struct(type_identifier).to_owned(),
                path: format!("{ACTIVE_STRIP}.modifiers[\"{}\"]", quoted(&modifier.name)),
            }
        })
        .collect()
}

fn add_modifier_curves(strip: &Strip, content: &mut PropertiesContent) {
    for (index, modifier) in strip.modifiers.iter().enumerate() {
        let mappings = match &modifier.settings {
            StripModifierSettings::Curves { curve_mapping } | StripModifierSettings::HueCorrect { curve_mapping } => {
                vec![curve_mapping]
            }
            StripModifierSettings::SoundEqualizer { bands } => {
                content.computed_texts.extend(bands.iter().enumerate().map(|(band, found)| {
                    let range = format!("{:.2} Hz – {:.2} Hz", found.minimum_frequency_hz, found.maximum_frequency_hz);

                    (modifier_widget_key(index, &format!("{STRIP_BAND_KEY}{band}")), range)
                }));

                bands.iter().map(|band| &band.curve_mapping).collect()
            }
            _ => continue,
        };

        for (band, mapping) in mappings.into_iter().enumerate() {
            let owner =
                CurveMappingOwner::StripModifier { strip: strip.id.0, modifier: index as u32, band: band as u32 };
            let control_id = format!("{CURVE_MAPPING_PREFIX}{STRIP_MODIFIER_OWNER}.{}.{index}.{band}", strip.id.0);

            content.curves.push((
                modifier_widget_key(index, &format!("{STRIP_CURVE_KEY}{band}")),
                mapping_curve_content(control_id, owner, mapping),
            ));
        }
    }
}

pub fn add_strip_modifier_content(engine: &dyn SnapshotReads, content: &mut PropertiesContent) {
    let Some(strip) = active_strip_of(engine) else { return };

    content.strip_modifiers = stack_entries(strip);

    add_modifier_curves(strip, content);
}

pub fn strip_modifier_action(verb: StackVerb, name: String) -> Option<Action> {
    Some(Action::Sequencer(match verb {
        StackVerb::Apply | StackVerb::FillRange => return None,
        StackVerb::Activate => SequencerAction::StripModifierSetActive { modifier: name },
        StackVerb::MoveUp => SequencerAction::StripModifierMove { name, direction: Some(ModifierMoveDirection::Up) },
        StackVerb::MoveDown => {
            SequencerAction::StripModifierMove { name, direction: Some(ModifierMoveDirection::Down) }
        }
        StackVerb::Duplicate => SequencerAction::StripModifierDuplicate { modifier: name },
        StackVerb::Remove => SequencerAction::StripModifierRemove { name },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::sequencer::strip::id::StripId;
    use melyth_action_values::sequencer::strip::kind::StripKind;
    use melyth_action_values::sequencer::strip::modifier::StripModifier;

    #[test]
    fn a_card_is_rooted_at_its_modifier() {
        let mut strip = Strip::new(StripId(1), StripKind::Movie, 1, 1);

        strip.modifiers.push(StripModifier::new(StripModifierSettings::Mask, "Mask \"A\"".to_owned(), 1));

        let entries = stack_entries(&strip);
        let paths: Vec<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();

        assert_eq!(paths, ["scene.sequence_editor.active_strip.modifiers[\"Mask \\\"A\\\"\"]"]);
    }

    #[test]
    fn a_strip_modifier_is_never_applied() {
        assert!(strip_modifier_action(StackVerb::Apply, "Mask".to_owned()).is_none());
        assert!(matches!(
            strip_modifier_action(StackVerb::Remove, "Mask".to_owned()),
            Some(Action::Sequencer(SequencerAction::StripModifierRemove { .. }))
        ));
    }
}
