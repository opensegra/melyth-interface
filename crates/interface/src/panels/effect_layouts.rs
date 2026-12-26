use std::collections::HashMap;
use std::sync::OnceLock;

use crate::panels::layout_table::{CardLayout, CardLines, LayoutBuilder, parsed_layouts};
use crate::panels::properties_content::{PropertiesContent, StackEntry};

const EFFECT_LAYOUTS: [&str; 1] = [include_str!("../../data/interface/panels/effect_layouts.tsv")];
const EFFECT_KEYWORD: &str = "effect";
const BASE_STRUCT: &str = "ShaderFx";

static LAYOUT_LINES: OnceLock<HashMap<&'static str, CardLines>> = OnceLock::new();

fn layout_lines() -> &'static HashMap<&'static str, CardLines> {
    LAYOUT_LINES.get_or_init(|| parsed_layouts(&EFFECT_LAYOUTS, EFFECT_KEYWORD))
}

pub fn effect_layout(entry: &StackEntry, index: usize, content: &PropertiesContent) -> Option<CardLayout> {
    let lines = layout_lines().get(entry.struct_name.as_str())?;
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
    use crate::panels::property_definitions::property_definition;

    const EFFECT_STRUCTS: [&str; 9] = [
        "ShaderFxBlur",
        "ShaderFxColorize",
        "ShaderFxFlip",
        "ShaderFxGlow",
        "ShaderFxPixel",
        "ShaderFxRim",
        "ShaderFxShadow",
        "ShaderFxSwirl",
        "ShaderFxWave",
    ];

    #[test]
    fn every_effect_has_a_card() {
        for struct_name in EFFECT_STRUCTS {
            let entry = StackEntry {
                name: "Card".to_owned(),
                type_identifier: String::new(),
                struct_name: struct_name.to_owned(),
                path: "objects[\"Stroke\"].shader_effects[\"Card\"]".to_owned(),
            };
            let layout = effect_layout(&entry, 0, &PropertiesContent::default());

            assert!(layout.is_some_and(|found| found.body.len() > 1), "{struct_name}");
        }
    }

    #[test]
    fn every_row_shows_a_setting_its_effect_has() {
        for (struct_name, lines) in layout_lines() {
            let rows = lines
                .body
                .iter()
                .chain(lines.subpanels.iter().flat_map(|found| found.header.iter().chain(&found.body)));

            for line in rows.filter(|line| line.kind == "prop") {
                let identifier = line.arguments[0];
                let is_known = [*struct_name, BASE_STRUCT]
                    .into_iter()
                    .any(|owner| property_definition(&format!("{owner}.{identifier}")).is_some());

                assert!(is_known, "{struct_name}.{identifier}");
            }
        }
    }
}
