use std::collections::HashSet;

use crate::panels::panel_definition::PanelDefinition;
use crate::panels::physics_add_grid::rigid_body_world_button;
use crate::panels::physics_panels::physics_panels;
use crate::panels::properties_content::PropertiesContent;

const WORLD_PANEL: &str = "SCENE_PT_rigid_body_world";
const SCENE_TAB: &str = "scene";

pub fn with_rigid_body_world(panels: Vec<PanelDefinition>, content: &PropertiesContent) -> Vec<PanelDefinition> {
    let card = physics_panels(content, SCENE_TAB);
    let root = card.first();
    let root_id = root.map(|found| found.id.clone());
    let header = root.map(|found| found.header.clone()).unwrap_or_default();
    let body = match root {
        Some(found) => found.body.clone(),
        None => rigid_body_world_button(content).unwrap_or_default(),
    };

    let card_ids: HashSet<&str> = card.iter().map(|panel| panel.id.as_str()).collect();
    let mut built: Vec<PanelDefinition> = Vec::with_capacity(panels.len() + card.len());
    let mut world_placed = false;

    for panel in panels {
        if panel.id == WORLD_PANEL {
            if !world_placed {
                built.push(PanelDefinition { header: header.clone(), body: body.clone(), ..panel });
                world_placed = true;
            }

            continue;
        }

        let drawn_by_card = card_ids.contains(panel.id.as_str()) || panel.parent.as_deref() == Some(WORLD_PANEL);

        if drawn_by_card {
            continue;
        }

        built.push(panel);
    }

    built.extend(card.into_iter().skip(1).map(|panel| nested_under_world(panel, root_id.as_deref())));

    built
}

fn nested_under_world(panel: PanelDefinition, root_id: Option<&str>) -> PanelDefinition {
    let under_root = panel.parent.as_deref() == root_id;
    let parent = match under_root {
        true => Some(WORLD_PANEL.to_owned()),
        false => panel.parent.clone(),
    };

    PanelDefinition { parent, ..panel }
}

#[cfg(test)]
mod tests {
    use crate::hit_path::pressed_operation::PressedOperation;
    use crate::panels::panel_row::PanelRow;
    use crate::panels::properties_content::PhysicsCard;
    use melyth_action_values::operator_connection::OperatorId;

    use super::*;

    fn scene_panels() -> Vec<PanelDefinition> {
        vec![PanelDefinition {
            id: WORLD_PANEL.to_owned(),
            tab: SCENE_TAB.to_owned(),
            title: "Rigid Body World".to_owned(),
            parent: None,
            closed_at_first: true,
            hides_header: false,
            shown_when: None,
            header: Vec::new(),
            body: Vec::new(),
        }]
    }

    fn content_with_world() -> PropertiesContent {
        PropertiesContent {
            physics: vec![PhysicsCard {
                kind: "RIGID_BODY_WORLD".to_owned(),
                tab: SCENE_TAB.to_owned(),
                struct_name: "RigidBodyWorld".to_owned(),
                path: "scene.rigid_body_world".to_owned(),
                object_path: "scene".to_owned(),
                cache_slot: 0,
            }],
            ..PropertiesContent::default()
        }
    }

    fn operations_in(rows: &[PanelRow]) -> Vec<(PressedOperation, bool)> {
        let mut found = Vec::new();

        for row in rows {
            if let PanelRow::Operator { operation, enabled, .. } = row {
                found.push((operation.clone(), *enabled));
            }

            found.extend(operations_in(row.child_rows()));
        }

        found
    }

    fn offers(rows: &[PanelRow], operator: OperatorId) -> bool {
        operations_in(rows).iter().any(|(operation, enabled)| operation.operator() == Some(operator) && *enabled)
    }

    #[test]
    fn a_scene_without_a_world_offers_to_add_one() {
        let built = with_rigid_body_world(scene_panels(), &PropertiesContent::default());

        assert_eq!(built.len(), 1);
        assert!(offers(&built[0].body, OperatorId::RIGIDBODY_WORLD_ADD), "{:?}", built[0].body);
    }

    #[test]
    fn the_world_card_the_scene_table_expands_is_drawn_once_under_the_world_panel() {
        let content = content_with_world();
        let mut panels = scene_panels();

        panels.push(PanelDefinition {
            id: "SCENE_PT_rigid_body_world_settings".to_owned(),
            title: "Settings".to_owned(),
            parent: Some(WORLD_PANEL.to_owned()),
            ..scene_panels().remove(0)
        });
        panels.extend(physics_panels(&content, SCENE_TAB));

        let built = with_rigid_body_world(panels, &content);
        let titles: Vec<&str> = built.iter().map(|panel| panel.title.as_str()).collect();

        assert_eq!(titles, ["Rigid Body World", "Settings", "Cache", "Field Weights"]);
        assert!(built.iter().skip(1).all(|panel| panel.parent.as_deref() == Some(WORLD_PANEL)), "{built:?}");
    }

    #[test]
    fn a_scene_with_a_world_draws_its_panels_under_it() {
        let built = with_rigid_body_world(scene_panels(), &content_with_world());
        let titles: Vec<&str> = built.iter().skip(1).map(|panel| panel.title.as_str()).collect();

        assert!(titles.contains(&"Settings"), "{titles:?}");
        assert!(titles.contains(&"Cache"), "{titles:?}");
        assert!(titles.contains(&"Field Weights"), "{titles:?}");
        assert!(built.iter().skip(1).all(|panel| panel.parent.is_some()));
        assert!(offers(&built[0].body, OperatorId::RIGIDBODY_WORLD_REMOVE), "{:?}", built[0].body);
    }

    #[test]
    fn the_worlds_collection_rows_draw_as_collection_pointers_with_no_arrival() {
        let built = with_rigid_body_world(scene_panels(), &content_with_world());
        let drawn = format!("{built:?}");

        assert_eq!(
            drawn.matches("IdPointer").count(),
            3,
            "the world's collection and constraints and the field weights' collection draw as collection pointers, \
             the way ../blender/scripts/startup/bl_ui/properties_scene.py:383-385 and \
             ../blender/source/blender/editors/interface/interface_utils.cc:251-275 draw them: {drawn}"
        );
        assert!(drawn.contains("scene.rigid_body_world.collection"), "{drawn}");
        assert!(drawn.contains("scene.rigid_body_world.constraints"), "{drawn}");
        assert!(
            !drawn.contains("arrives in #153"),
            "no row of the Rigid Body World card waits on #153 any more: {drawn}"
        );
    }
}
