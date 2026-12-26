use std::collections::HashMap;
use std::sync::OnceLock;

use melyth_action_values::rigging::line_style::data::LineStyleModifierStack;

use crate::panels::layout_table::{CardLayout, CardLines, LayoutBuilder, parsed_layouts};
use crate::panels::properties_content::{PropertiesContent, StackEntry};

const LINE_STYLE_LAYOUTS: [&str; 1] = [include_str!("../../data/interface/panels/line_style_layouts.tsv")];
const LINE_STYLE_KEYWORD: &str = "linestyle";
const STRUCT_SEPARATOR: char = '_';

pub const STYLE_MODULE_STRUCT: &str = "FreestyleModuleSettings";

static LAYOUT_LINES: OnceLock<HashMap<&'static str, CardLines>> = OnceLock::new();

fn layout_lines() -> &'static HashMap<&'static str, CardLines> {
    LAYOUT_LINES.get_or_init(|| parsed_layouts(&LINE_STYLE_LAYOUTS, LINE_STYLE_KEYWORD))
}

fn base_struct_of(struct_name: &str) -> &str {
    struct_name.split_once(STRUCT_SEPARATOR).map_or(struct_name, |(base, _)| base)
}

pub fn line_style_modifier_struct(stack: LineStyleModifierStack, type_identifier: &str) -> Option<&'static str> {
    LINE_STYLE_LAYOUTS.iter().flat_map(|source| source.lines()).find_map(|line| {
        let mut fields = line.split('\t');
        let (keyword, struct_name, identifier) = (fields.next()?, fields.next()?, fields.next()?);
        let is_wanted = keyword == LINE_STYLE_KEYWORD
            && identifier == type_identifier
            && base_struct_of(struct_name) == stack.struct_name();

        is_wanted.then_some(struct_name)
    })
}

pub fn line_style_layout(entry: &StackEntry, index: usize, content: &PropertiesContent) -> Option<CardLayout> {
    let lines = layout_lines().get(entry.struct_name.as_str())?;
    let builder = LayoutBuilder {
        struct_name: &entry.struct_name,
        base_struct: base_struct_of(&entry.struct_name),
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

    #[test]
    fn a_modifier_type_names_the_card_of_its_own_stack() {
        let along = |stack| line_style_modifier_struct(stack, "ALONG_STROKE");

        assert_eq!(along(LineStyleModifierStack::Color), Some("LineStyleColorModifier_AlongStroke"));
        assert_eq!(along(LineStyleModifierStack::Thickness), Some("LineStyleThicknessModifier_AlongStroke"));
        assert_eq!(along(LineStyleModifierStack::Geometry), None);
    }

    #[test]
    fn every_row_shows_a_setting_its_modifier_has() {
        assert_eq!(layout_lines().len(), 40);

        for (struct_name, lines) in layout_lines() {
            for line in lines.body.iter().filter(|line| line.kind == "prop") {
                let identifier = line.arguments[0];
                let is_known = [*struct_name, base_struct_of(struct_name)]
                    .into_iter()
                    .any(|owner| property_definition(&format!("{owner}.{identifier}")).is_some());

                assert!(is_known, "{struct_name}.{identifier}");
            }
        }
    }
}
