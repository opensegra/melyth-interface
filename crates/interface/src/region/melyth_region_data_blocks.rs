use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::data_block_template::{browse_path, browsed_family_of, new_family_of, unlinked_family_of};
use crate::panels::palette_rows::{PAINT_CURVE_FAMILY, PALETTE_FAMILY};
use crate::panels::properties_content::PropertiesContent;
use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::part_selection::ClickSelect;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_actions::actions_paint::paint_action::PaintAction;
use melyth_actions::data::DataAction;
use melyth_actions::mesh::mesh_data_actions::mesh_data_action::MeshDataAction;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::object::object_data_actions::object_data_action::ObjectDataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::object_facts::ObjectFacts;
use melyth_engine_session::scene_facts::SceneFacts;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::region::annotation_rows::{
    ANNOTATION_FAMILY, AnnotationSubject, new_annotation_action, unlinked_annotation_action,
};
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

pub fn choices_of(engine: &dyn SnapshotReads, kind: DataBlockKind) -> Vec<ChoiceOption> {
    engine.data_block_rows(kind).iter().map(|row| choice(row.id, &row.name)).collect()
}

pub fn add_data_block_choices(
    engine: &dyn SnapshotReads,
    (part, object): (Option<PartId>, Option<&ObjectFacts>),
    scene: Option<&SceneFacts>,
    content: &mut PropertiesContent,
) {
    let slot_material = object.and_then(|found| found.active_material.as_ref()).map(|material| material.id);
    let world = scene.and_then(|found| found.world.as_ref());
    let layers = scene
        .map(|found| {
            found.view_layers.names.iter().enumerate().map(|(index, name)| choice(index as u64, name)).collect()
        })
        .unwrap_or_default();
    let active_layer = scene.and_then(|found| found.view_layers.active).map(|index| index as u64);

    push_family(content, OBJECT_FAMILY, choices_of(engine, DataBlockKind::Object), part.map(|id| id.0));
    push_family(content, MATERIAL_FAMILY, choices_of(engine, DataBlockKind::Material), slot_material);
    push_family(content, WORLD_FAMILY, choices_of(engine, DataBlockKind::World), world.map(|found| found.id));
    push_family(content, SCENE_FAMILY, choices_of(engine, DataBlockKind::Scene), scene.map(|found| found.id));
    push_family(content, VIEW_LAYER_FAMILY, layers, active_layer);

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

pub fn data_block_operator_request(paint_mode: Option<PaintMode>, operation: &PressedOperation) -> Option<Action> {
    if let Some(family) = new_family_of(operation) {
        return match family {
            MATERIAL_FAMILY => Some(Action::ObjectData(ObjectDataAction::NewMaterial { part: None })),
            WORLD_FAMILY => Some(Action::MeshData(MeshDataAction::NewWorld)),
            SCENE_FAMILY => Some(Action::Data(DataAction::NewScene { kind: Default::default() })),
            VIEW_LAYER_FAMILY => Some(Action::Data(DataAction::AddViewLayer { kind: Default::default() })),
            ANNOTATION_FAMILY => Some(new_annotation_action(AnnotationSubject::Scene)),
            PALETTE_FAMILY => Some(Action::Paint(PaintAction::NewPalette { paint_mode })),
            PAINT_CURVE_FAMILY => Some(Action::Paint(PaintAction::NewPaintCurve { paint_mode })),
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
        PALETTE_FAMILY => Some(Action::Paint(PaintAction::ChoosePalette { name: None, paint_mode })),
        PAINT_CURVE_FAMILY => Some(Action::Paint(PaintAction::ChoosePaintCurve { name: None, paint_mode })),
        ANNOTATION_FAMILY => Some(unlinked_annotation_action(AnnotationSubject::Scene)),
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
            "new.palette",
            "unlink.palette",
        ] {
            assert!(built(data_block_operator_request(None, &template(qualifier))), "{qualifier}");
        }

        assert!(data_block_operator_request(None, &template("new.texture")).is_none());
    }
}
