use std::collections::HashMap;
use std::sync::OnceLock;

use crate::panels::layout_table::{CardLayout, CardLines, LayoutBuilder, parsed_layouts};
use crate::panels::properties_content::PropertiesContent;

const PHYSICS_LAYOUTS: [&str; 4] = [
    include_str!("../../data/interface/panels/physics_layouts.tsv"),
    include_str!("../../data/interface/panels/physics_layouts_fluid_and_paint.tsv"),
    include_str!("../../data/interface/panels/physics_layouts_particles.tsv"),
    include_str!("../../data/interface/panels/physics_layouts_scene.tsv"),
];
const PHYSICS_KEYWORD: &str = "physics";
const OBJECT_STRUCT: &str = "Object";

static LAYOUT_LINES: OnceLock<HashMap<&'static str, CardLines>> = OnceLock::new();

fn layout_lines() -> &'static HashMap<&'static str, CardLines> {
    LAYOUT_LINES.get_or_init(|| parsed_layouts(&PHYSICS_LAYOUTS, PHYSICS_KEYWORD))
}

pub fn physics_kinds() -> Vec<&'static str> {
    let mut kinds: Vec<&'static str> = layout_lines().keys().copied().collect();

    kinds.sort_unstable();

    kinds
}

pub fn physics_layout(
    kind: &str,
    struct_name: &str,
    root: &str,
    object_root: &str,
    index: usize,
    content: &PropertiesContent,
) -> Option<CardLayout> {
    let lines = layout_lines().get(kind)?;
    let builder = LayoutBuilder {
        struct_name,
        base_struct: OBJECT_STRUCT,
        root,
        object_root,
        names_definitions: true,
        index,
        content,
    };

    Some(builder.card_layout(lines))
}

pub fn physics_kind_of_panel(reference_id: &str) -> Option<&'static str> {
    layout_lines()
        .iter()
        .find(|(_, lines)| lines.subpanels.iter().any(|subpanel| subpanel.reference_id == reference_id))
        .map(|(kind, _)| *kind)
}

pub fn physics_layout_sources() -> impl Iterator<Item = &'static str> {
    PHYSICS_LAYOUTS.iter().copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::panel_row::PanelRow;
    use melyth_interface_draw::layout_tree::PropertyControl;

    const ROOT: &str = "objects[\"Cube\"].modifiers[\"Cloth\"]";
    const OBJECT: &str = "objects[\"Cube\"]";

    fn cloth() -> CardLayout {
        physics_layout("CLOTH", "ClothModifier", ROOT, OBJECT, 0, &PropertiesContent::default())
            .expect("the cloth card has a layout")
    }

    #[test]
    fn every_physics_kind_builds_a_layout() {
        let kinds = physics_kinds();

        assert_eq!(kinds.len(), 11, "{kinds:?}");

        for kind in kinds {
            let layout = physics_layout(kind, "ClothModifier", ROOT, OBJECT, 0, &PropertiesContent::default());

            assert!(layout.is_some_and(|found| !found.subpanels.is_empty()), "{kind}");
        }
    }

    #[test]
    fn the_cloth_card_roots_its_rows_at_the_modifier() {
        let layout = cloth();
        let quality = layout.subpanels.iter().any(|subpanel| subpanel.body.iter().any(holds_quality_steps));

        assert!(quality);
    }

    #[test]
    fn a_cloth_subpanel_names_its_parent() {
        let layout = cloth();
        let parented = layout.subpanels.iter().filter(|subpanel| subpanel.parent.is_some()).count();

        assert!(parented >= 6, "{parented}");
        assert_eq!(layout.subpanels.first().map(|subpanel| subpanel.title.clone()), Some("Cloth".to_owned()));
    }

    #[test]
    fn a_fluid_row_carries_its_reference_condition() {
        let layout = physics_layout("FLUID", "FluidModifier", ROOT, OBJECT, 0, &PropertiesContent::default())
            .expect("the fluid card has a layout");
        let expected = format!("{ROOT}.fluid_type == \"DOMAIN\"");

        assert!(
            layout.subpanels.iter().flat_map(|subpanel| subpanel.body.iter()).any(|node| shows_on(node, &expected))
        );
    }

    #[test]
    fn physics_textures_are_pointer_rows() {
        for (kind, field) in [
            ("FORCE_FIELD", "texture"),
            ("FLUID", "flow_settings.noise_texture"),
            ("PARTICLES", "settings.active_texture"),
        ] {
            let layout = physics_layout(kind, "", ROOT, OBJECT, 0, &PropertiesContent::default())
                .unwrap_or_else(|| panic!("{kind} has a layout"));
            let wanted = format!("{ROOT}.{field}");
            let mut rows = layout.subpanels.iter().flat_map(|subpanel| subpanel.body.iter());

            assert!(rows.any(|row| holds_pointer(row, &wanted)), "{kind}");
        }
    }

    fn holds_pointer(node: &PanelRow, wanted: &str) -> bool {
        match node {
            PanelRow::Property { field, control: PropertyControl::IdPointer { .. }, .. } => field == wanted,
            PanelRow::Row { children, .. } | PanelRow::Column { children, .. } | PanelRow::Shown { children, .. } => {
                children.iter().any(|child| holds_pointer(child, wanted))
            }
            _ => false,
        }
    }

    fn holds_quality_steps(node: &PanelRow) -> bool {
        match node {
            PanelRow::Property { field: path, label, .. } => {
                path == "objects[\"Cube\"].modifiers[\"Cloth\"].settings.quality" && label == "Quality Steps"
            }
            PanelRow::Row { children, .. } | PanelRow::Column { children, .. } | PanelRow::Shown { children, .. } => {
                children.iter().any(holds_quality_steps)
            }
            _ => false,
        }
    }

    fn shows_on(node: &PanelRow, condition: &str) -> bool {
        match node {
            PanelRow::Shown { condition: found, children } => {
                found.source() == condition || children.iter().any(|child| shows_on(child, condition))
            }
            PanelRow::Row { children, .. } | PanelRow::Column { children, .. } => {
                children.iter().any(|child| shows_on(child, condition))
            }
            _ => false,
        }
    }
}
