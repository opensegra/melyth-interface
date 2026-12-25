use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::data_block_template::{browse_path, browsed_family_of, new_family_of, unlinked_family_of};
use crate::panels::properties_content::PropertiesContent;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::part_selection::ClickSelect;
use melyth_actions::data::DataAction;
use melyth_actions::mesh::mesh_data_actions::mesh_data_action::MeshDataAction;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::object::object_data_actions::object_data_action::ObjectDataAction;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_actions::operator_ids::Action;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

use crate::region::path_key_quoting::quoted;

const OBJECT_FAMILY: &str = "object";
const MATERIAL_FAMILY: &str = "material";
const WORLD_FAMILY: &str = "world";
const SCENE_FAMILY: &str = "scene";
const VIEW_LAYER_FAMILY: &str = "view_layer";
const LINE_STYLE_FAMILY: &str = "linestyle";
const LINE_STYLE_TEXTURE_FAMILY: &str = "linestyle_texture";

fn choice(id: u64, name: &str) -> ChoiceOption {
    ChoiceOption { identifier: id.to_string(), label: name.to_owned(), icon: None, tooltip: None, arrives: None }
}

fn push_family(content: &mut PropertiesContent, family: &str, options: Vec<ChoiceOption>, current: Option<u64>) {
    let shown = current.map_or(ShownValue::Missing, |id| ShownValue::Choice(id.to_string()));

    content.local_values.push((browse_path(family), shown));
    content.data_block_choices.push((family.to_owned(), options));
}

pub fn add_data_block_choices(engine: &EngineSnapshot, part: Option<PartId>, content: &mut PropertiesContent) {
    let project = engine.project();
    let objects = project.parts().iter().map(|found| choice(found.id.0, &found.name)).collect();
    let materials = project.materials().iter().map(|found| choice(found.id.0, &found.name)).collect();
    let worlds = project.worlds().iter().map(|found| choice(found.id.0, &found.name)).collect();
    let slot_material = part
        .and_then(|id| project.parts().by_id(id))
        .and_then(|found| project.active_material(found))
        .map(|material| material.0);
    let world = project.scene_world();

    push_family(content, OBJECT_FAMILY, objects, part.map(|id| id.0));
    push_family(content, MATERIAL_FAMILY, materials, slot_material);
    push_family(content, WORLD_FAMILY, worlds, world.map(|found| found.id.0));

    let scenes = project.scenes().iter().map(|found| choice(found.id.0, &found.name)).collect();
    let active_scene = project.scenes().get(project.active_scene_index());
    let layers = active_scene
        .map(|scene| {
            scene.view_layers.iter().enumerate().map(|(index, layer)| choice(index as u64, &layer.name)).collect()
        })
        .unwrap_or_default();

    push_family(content, SCENE_FAMILY, scenes, active_scene.map(|scene| scene.id.0));
    push_family(content, VIEW_LAYER_FAMILY, layers, active_scene.map(|scene| scene.active_view_layer as u64));

    if let Some(found) = world {
        content.data_block_names.push((WORLD_FAMILY.to_owned(), format!("worlds[\"{}\"].name", quoted(&found.name))));
    }
}

pub fn data_block_browse_request(path: &str, shown: &ShownValue) -> Option<Action> {
    let family = browsed_family_of(path)?;
    let ShownValue::Choice(identifier) = shown else { return None };

    let id = identifier.parse::<u64>().ok()?;

    match family {
        OBJECT_FAMILY => Some(Action::Object(ObjectAction::Select { part: Some(id), mode: ClickSelect::Set })),
        MATERIAL_FAMILY => {
            Some(Action::ObjectData(ObjectDataAction::SetSlotMaterial { part: None, slot: None, material: Some(id) }))
        }
        WORLD_FAMILY => Some(Action::MeshData(MeshDataAction::SetSceneWorld { world: Some(id) })),
        SCENE_FAMILY => Some(Action::Data(DataAction::SetActiveScene { scene: id })),
        VIEW_LAYER_FAMILY => Some(Action::Data(DataAction::SetActiveViewLayer { index: id as usize })),
        _ => None,
    }
}

pub fn data_block_operator_request(operation: &PressedOperation) -> Option<Action> {
    if let Some(family) = new_family_of(operation) {
        return match family {
            MATERIAL_FAMILY => Some(Action::ObjectData(ObjectDataAction::NewMaterial { part: None })),
            WORLD_FAMILY => Some(Action::MeshData(MeshDataAction::NewWorld)),
            SCENE_FAMILY => Some(Action::Data(DataAction::NewScene { kind: Default::default() })),
            VIEW_LAYER_FAMILY => Some(Action::Data(DataAction::AddViewLayer { kind: Default::default() })),
            LINE_STYLE_FAMILY => Some(Action::Data(DataAction::NewFreestyleLineStyle)),
            LINE_STYLE_TEXTURE_FAMILY => Some(Action::Data(DataAction::NewLineStyleTexture)),
            _ => None,
        };
    }

    match unlinked_family_of(operation)? {
        MATERIAL_FAMILY => {
            Some(Action::ObjectData(ObjectDataAction::SetSlotMaterial { part: None, slot: None, material: None }))
        }
        WORLD_FAMILY => Some(Action::MeshData(MeshDataAction::SetSceneWorld { world: None })),
        SCENE_FAMILY => Some(Action::Data(DataAction::DeleteScene { scene: None })),
        VIEW_LAYER_FAMILY => Some(Action::Data(DataAction::RemoveViewLayer { index: None })),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::row_operation::PanelTemplate;
    use melyth_action_values::operator_connection::choice::OperatorChoice;

    fn built(request: Option<Action>) -> bool {
        request.is_some()
    }

    #[test]
    fn browsing_picks_the_data_block_through_its_action() {
        assert!(built(data_block_browse_request("template_id.object", &ShownValue::Choice("3".to_owned()))));
        assert!(built(data_block_browse_request("template_id.material", &ShownValue::Choice("5".to_owned()))));
        assert!(built(data_block_browse_request("template_id.world", &ShownValue::Choice("1".to_owned()))));
        assert!(built(data_block_browse_request("template_id.scene", &ShownValue::Choice("1".to_owned()))));
        assert!(built(data_block_browse_request("template_id.view_layer", &ShownValue::Choice("0".to_owned()))));
        assert!(data_block_browse_request("template_id.data", &ShownValue::Choice("1".to_owned())).is_none());
    }

    #[test]
    fn new_and_unlink_reach_registered_actions() {
        let template = |qualifier: &str| PressedOperation::Template {
            template: PanelTemplate::Id,
            choice: OperatorChoice::parse_choice(qualifier),
        };

        for qualifier in [
            "new.material",
            "new.world",
            "unlink.material",
            "unlink.world",
            "new.scene",
            "unlink.scene",
            "new.view_layer",
            "unlink.view_layer",
            "new.linestyle",
            "new.linestyle_texture",
        ] {
            assert!(built(data_block_operator_request(&template(qualifier))), "{qualifier}");
        }

        assert!(data_block_operator_request(&template("new.texture")).is_none());
    }
}
