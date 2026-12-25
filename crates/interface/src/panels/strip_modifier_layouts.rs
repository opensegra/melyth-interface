use std::collections::HashMap;
use std::sync::OnceLock;

use crate::panels::layout_table::{CardLayout, CardLines, LayoutBuilder, parsed_layouts};
use crate::panels::properties_content::{PropertiesContent, StackEntry};

const STRIP_MODIFIER_LAYOUTS: [&str; 1] = [include_str!("../../data/interface/panels/strip_modifier_layouts.tsv")];
const STRIP_MODIFIER_KEYWORD: &str = "stripmodifier";
const BASE_STRUCT: &str = "StripModifier";
const SOUND_MODIFIERS: [&str; 3] = ["SOUND_EQUALIZER", "PITCH", "ECHO"];

static LAYOUT_LINES: OnceLock<HashMap<&'static str, CardLines>> = OnceLock::new();

fn layout_lines() -> &'static HashMap<&'static str, CardLines> {
    LAYOUT_LINES.get_or_init(|| parsed_layouts(&STRIP_MODIFIER_LAYOUTS, STRIP_MODIFIER_KEYWORD))
}

pub fn is_sound_modifier(type_identifier: &str) -> bool {
    SOUND_MODIFIERS.contains(&type_identifier)
}

pub fn strip_modifier_struct(type_identifier: &str) -> &'static str {
    match type_identifier {
        "COLOR_BALANCE" => "ColorBalanceModifier",
        "CURVES" => "CurvesModifier",
        "HUE_CORRECT" => "HueCorrectModifier",
        "BRIGHT_CONTRAST" => "BrightContrastModifier",
        "WHITE_BALANCE" => "WhiteBalanceModifier",
        "TONEMAP" => "SequencerTonemapModifierData",
        "SOUND_EQUALIZER" => "SoundEqualizerModifier",
        "COMPOSITOR" => "SequencerCompositorModifierData",
        "PITCH" => "PitchModifier",
        "ECHO" => "EchoModifier",
        _ => BASE_STRUCT,
    }
}

pub fn strip_modifier_layout(entry: &StackEntry, index: usize, content: &PropertiesContent) -> Option<CardLayout> {
    let lines = layout_lines().get(entry.type_identifier.as_str())?;
    let builder = LayoutBuilder {
        struct_name: &entry.struct_name,
        base_struct: BASE_STRUCT,
        root: &entry.path,
        object_root: &entry.path,
        names_definitions: false,
        index,
        content,
    };

    Some(builder.card_layout(lines))
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::sequencer::strip::modifier::StripModifierSettings;

    fn entry(type_identifier: &str) -> StackEntry {
        StackEntry {
            name: "Card".to_owned(),
            type_identifier: type_identifier.to_owned(),
            struct_name: strip_modifier_struct(type_identifier).to_owned(),
            path: "scene.sequence_editor.active_strip.modifiers[\"Card\"]".to_owned(),
        }
    }

    #[test]
    fn every_strip_modifier_has_a_card() {
        for identifier in StripModifierSettings::IDENTIFIERS {
            let layout = strip_modifier_layout(&entry(identifier), 0, &PropertiesContent::default());

            assert!(layout.is_some_and(|found| !found.body.is_empty()), "{identifier}");
        }
    }

    #[test]
    fn only_picture_modifiers_take_a_mask() {
        let subpanels = |identifier: &str| {
            strip_modifier_layout(&entry(identifier), 0, &PropertiesContent::default())
                .map(|found| found.subpanels.len())
        };

        assert_eq!(subpanels("CURVES"), Some(1));
        assert_eq!(subpanels("ECHO"), Some(0));
    }
}
