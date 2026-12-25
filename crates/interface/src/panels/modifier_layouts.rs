use std::collections::HashMap;
use std::sync::OnceLock;

use crate::panels::layout_table::{CardLayout, CardLines, LayoutBuilder, parsed_layouts};
use crate::panels::properties_content::PropertiesContent;

const MODIFIER_LAYOUTS: [&str; 3] = [
    include_str!("../../data/interface/panels/modifier_layouts.tsv"),
    include_str!("../../data/interface/panels/modifier_layouts_grease_pencil.tsv"),
    include_str!("../../data/interface/panels/modifier_layouts_grease_pencil_lineart.tsv"),
];
const MODIFIER_KEYWORD: &str = "modifier";
const STRUCT_SUFFIX: &str = "Modifier";
const BASE_STRUCT: &str = "Modifier";

static LAYOUT_LINES: OnceLock<HashMap<&'static str, CardLines>> = OnceLock::new();

fn layout_lines() -> &'static HashMap<&'static str, CardLines> {
    LAYOUT_LINES.get_or_init(|| parsed_layouts(&MODIFIER_LAYOUTS, MODIFIER_KEYWORD))
}

fn layout_keys_by_struct() -> &'static HashMap<String, &'static str> {
    static KEYS: OnceLock<HashMap<String, &'static str>> = OnceLock::new();

    KEYS.get_or_init(|| layout_lines().keys().map(|key| (format!("{key}{STRUCT_SUFFIX}"), *key)).collect())
}

pub fn modifier_layout(struct_name: &str, root: &str, index: usize, content: &PropertiesContent) -> Option<CardLayout> {
    let key = layout_keys_by_struct().get(struct_name).copied().unwrap_or(struct_name);
    let lines = layout_lines().get(key)?;
    let builder = LayoutBuilder {
        struct_name,
        base_struct: BASE_STRUCT,
        root,
        object_root: root,
        names_definitions: false,
        index,
        content,
    };

    Some(builder.card_layout(lines))
}

pub fn modifier_layout_sources() -> impl Iterator<Item = &'static str> {
    MODIFIER_LAYOUTS.iter().copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::modifier_command::ModifierCommand;
    use crate::panels::panel_row::PanelRow;

    const ROOT: &str = "objects[\"Cube\"].modifiers[\"Array\"]";

    #[test]
    fn every_listed_modifier_builds_a_layout() {
        let names: Vec<&str> = layout_lines().keys().copied().collect();

        assert!(names.len() >= 45, "{names:?}");

        for name in names {
            let layout = modifier_layout(&format!("{name}Modifier"), ROOT, 0, &PropertiesContent::default());

            assert!(layout.is_some_and(|found| !found.body.is_empty() || !found.subpanels.is_empty()), "{name}");
        }
    }

    #[test]
    fn the_array_layout_keeps_its_fit_conditions_and_subpanels() {
        let layout = modifier_layout("ArrayModifier", ROOT, 2, &PropertiesContent::default());
        let expected = format!("{ROOT}.fit_type == \"FIXED_COUNT\"");
        let has_condition = layout.as_ref().is_some_and(|found| {
            found
                .body
                .iter()
                .any(|node| matches!(node, PanelRow::Shown { condition, .. } if condition.source() == expected))
        });

        assert!(has_condition);
        assert_eq!(layout.map(|found| found.subpanels.len()), Some(6));
    }

    fn contains_node(nodes: &[PanelRow], wanted: &dyn Fn(&PanelRow) -> bool) -> bool {
        nodes.iter().any(|node| {
            wanted(node)
                || match node {
                    PanelRow::Row { children, .. }
                    | PanelRow::Column { children, .. }
                    | PanelRow::Split { children, .. }
                    | PanelRow::Boxed { children }
                    | PanelRow::Shown { children, .. }
                    | PanelRow::Tooltip { children, .. }
                    | PanelRow::ActiveWhen { children, .. }
                    | PanelRow::EnabledWhen { children, .. }
                    | PanelRow::Inactive { children } => contains_node(children, wanted),
                    _ => false,
                }
        })
    }

    fn every_node(layout: &CardLayout) -> Vec<PanelRow> {
        let mut nodes = layout.body.clone();

        for subpanel in &layout.subpanels {
            nodes.extend(subpanel.header.clone());
            nodes.extend(subpanel.body.clone());
        }

        nodes
    }

    #[test]
    fn inactive_rows_keep_their_reference_condition() {
        let layout = modifier_layout("ArrayModifier", ROOT, 0, &PropertiesContent::default());
        let expected = format!("{ROOT}.use_relative_offset");
        let nodes = layout.as_ref().map(every_node).unwrap_or_default();

        assert!(contains_node(&nodes, &|node| matches!(
            node,
            PanelRow::ActiveWhen { condition, children } if condition.source() == expected && !children.is_empty()
        )));
    }

    #[test]
    fn computed_text_curves_and_cache_rows_come_from_the_content() {
        let mut content = PropertiesContent::default();

        content.computed_texts.push(("modifier.1.face_count".to_owned(), "Face Count: 1,024".to_owned()));
        content
            .curves
            .push(("modifier.1.profile".to_owned(), crate::panels::properties_content::CurveContent::default()));
        content.panel_roots.push(("modifier.1.cache_file".to_owned(), "cache_files[\"Walk\"]".to_owned()));

        let decimate = modifier_layout("DecimateModifier", ROOT, 1, &content).map(|found| every_node(&found));
        let bevel = modifier_layout("BevelModifier", ROOT, 1, &content).map(|found| every_node(&found));
        let cache = modifier_layout("MeshSequenceCacheModifier", ROOT, 1, &content).map(|found| every_node(&found));
        let bare_decimate =
            modifier_layout("DecimateModifier", ROOT, 1, &PropertiesContent::default()).map(|found| every_node(&found));

        assert!(contains_node(&decimate.unwrap_or_default(), &|node| matches!(
            node, PanelRow::Label { text, .. } if text == "Face Count: 1,024"
        )));
        assert!(!contains_node(&bare_decimate.unwrap_or_default(), &|node| matches!(
            node, PanelRow::Label { text, .. } if text.starts_with("Face Count")
        )));
        assert!(contains_node(&bevel.unwrap_or_default(), &|node| matches!(node, PanelRow::CurveMapping { .. })));
        assert!(contains_node(&cache.unwrap_or_default(), &|node| matches!(
            node, PanelRow::Property { field: path, .. } if path == "cache_files[\"Walk\"].frame_offset"
        )));
    }

    #[test]
    fn modifier_commands_round_trip() {
        let command = ModifierCommand {
            action: "multires_subdivide".to_owned(),
            index: 1,
            fields: vec![("mode".to_owned(), "simple".to_owned())],
            part_only: false,
        };

        assert_eq!(ModifierCommand::parse(&command.id()), Some(command));
    }
}
