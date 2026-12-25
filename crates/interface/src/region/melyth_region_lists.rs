use crate::panels::list_site::list_of_key;
use crate::panels::modifier_widget_keys::{
    CACHE_FILE_KEY, CACHE_LAYERS_KEY, modifier_index_of_key, modifier_widget_key,
};
use crate::panels::properties_content::ListContent;
use crate::panels::properties_content::{ListRowOperator, PropertiesContent};
use crate::region::melyth_region_list_rows::ListRowRequest;
use crate::region::melyth_region_physics_lists::physics_card_row_request;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::import::shape_key_owner::ShapeKeyOwner;
use melyth_action_values::rigging::mesh_marker_operations::ShapeKeyOperation;
use melyth_actions::mesh::mesh_data_actions::mesh_data_action::MeshDataAction;
use melyth_actions::object::object_data_actions::object_data_action::ObjectDataAction;
use melyth_actions::operator_ids::Action;
use melyth_operators::editing_mesh_core::mesh_attribute_edits::mesh_attribute_reads::MeshAttributeReads;
use melyth_operators::physics_card_lists::particle_system_rows;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;
use melyth_actions::actions_paint::paint_action::PaintAction;
use melyth_sculpt_paint_core::texture_paint_core_projection::paint_slots::paint_slots;
use melyth_actions::actions_physics::particle_action::ParticleAction;

pub const VERTEX_GROUPS: &str = "vertex_groups";

pub const UV_LAYERS: &str = "uv_layers";

pub const COLOR_ATTRIBUTES: &str = "color_attributes";

pub const ATTRIBUTES: &str = "attributes";

pub const SHAPE_KEYS: &str = "shape_keys";

pub const SELECTION_SETS: &str = "selection_sets";

pub const PARTICLE_SYSTEMS: &str = "particle_systems";

pub const MATERIAL_SLOTS: &str = "material_slots";

pub const ADD_ONS: &str = "addons";

pub const ADD_ONS_ARRIVAL: &str = "#157";

pub const TEXTURE_PAINT_SLOTS: &str = "texture_paint_slots";

pub const GRIDS: &str = "grids";

pub fn listed(rows: Vec<String>, active: Option<usize>) -> ListContent {
    let active = active.filter(|index| *index < rows.len());

    ListContent { rows, active, arrival: None }
}

pub fn engine_lists_of(
    engine: &EngineSnapshot,
    part: Option<PartId>,
    mode: ViewportMode,
) -> Vec<(String, ListContent)> {
    let mut lists =
        vec![(ADD_ONS.to_owned(), ListContent { arrival: Some(ADD_ONS_ARRIVAL.to_owned()), ..ListContent::default() })];
    let Some(part_id) = part else { return lists };

    if let Some(systems) = particle_system_rows(engine, part_id) {
        let active = Some(systems.active).filter(|index| *index < systems.rows.len());

        lists.push((PARTICLE_SYSTEMS.to_owned(), ListContent { rows: systems.rows, active, arrival: None }));
    }

    if mode == ViewportMode::TexturePaint {
        lists.push((TEXTURE_PAINT_SLOTS.to_owned(), paint_slots_of(engine, part_id)));
    }
    if let Some(grids) = volume_grids_of(engine, part_id) {
        lists.push((GRIDS.to_owned(), grids));
    }

    if let Some(layers) = engine.mesh_attribute_layers(Some(part_id.0)) {
        let active_by_name = |names: &[String], active: Option<&String>| {
            active.and_then(|wanted| names.iter().position(|name| name == wanted))
        };
        let groups: Vec<String> = layers.vertex_groups.iter().map(|group| group.name.clone()).collect();
        let attributes: Vec<String> = layers.attributes.iter().map(|attribute| attribute.name.clone()).collect();
        let colours: Vec<String> = layers.color_attributes.iter().map(|attribute| attribute.name.clone()).collect();
        let active_attribute = active_by_name(&attributes, Some(&layers.active_attribute));
        let active_colour = active_by_name(&colours, layers.active_color.as_ref());
        let active_uv = active_by_name(&layers.uv_maps, layers.active_uv_map.as_ref());

        lists.extend([
            (VERTEX_GROUPS.to_owned(), listed(groups, layers.active_vertex_group)),
            (ATTRIBUTES.to_owned(), listed(attributes, active_attribute)),
            (COLOR_ATTRIBUTES.to_owned(), listed(colours, active_colour)),
            (UV_LAYERS.to_owned(), listed(layers.uv_maps.clone(), active_uv)),
        ]);
    }

    let project = engine.project();
    let Some(part) = project.parts().by_id(part_id) else { return lists };

    if let Some(keys) = part.mesh.and_then(|mesh| project.mesh(mesh)).and_then(|mesh| mesh.shape_keys.as_ref()) {
        let names = keys.keys.iter().map(|key| key.name.clone()).collect();

        lists.push((SHAPE_KEYS.to_owned(), listed(names, Some(keys.active))));
    }
    if let Some(pose) = part.pose.as_deref() {
        let names = pose.selection_sets.iter().map(|set| set.name.clone()).collect();

        lists.push((SELECTION_SETS.to_owned(), listed(names, usize::try_from(pose.active_selection_set).ok())));
    }

    lists
}

pub fn paint_slots_of(engine: &EngineSnapshot, part_id: PartId) -> ListContent {
    let project = engine.project();
    let Some(part) = project.parts().by_id(part_id) else { return ListContent::default() };
    let Some(root) = project.active_material(part).and_then(|id| project.material(id)).map(|found| found.node_tree)
    else {
        return ListContent::default();
    };

    let slots = paint_slots(&|id| project.node_tree(id), root);
    let names = slots
        .iter()
        .map(|slot| {
            project
                .images()
                .iter()
                .find(|image| image.id.0 == slot.image)
                .map(|image| image.name.clone())
                .unwrap_or_default()
        })
        .collect();
    let active =
        slots.iter().position(|slot| project.node_tree(slot.tree).and_then(|tree| tree.active_node) == Some(slot.node));

    listed(names, active)
}

pub fn volume_grids_of(engine: &EngineSnapshot, part_id: PartId) -> Option<ListContent> {
    let volume_id = engine.project().parts().by_id(part_id)?.kind.volume()?;
    let active = engine.project().volume(volume_id).map(|volume| volume.active_grid as usize);
    let names = engine.evaluated_outputs().volume_listing(volume_id).grids.into_iter().map(|grid| grid.name).collect();

    Some(listed(names, active))
}

pub fn list_row_request(
    content: &PropertiesContent,
    engine: &EngineSnapshot,
    row: &ListRowOperator,
) -> Option<ListRowRequest> {
    let name = content.list(&row.list)?.rows.get(row.index)?.clone();
    let (list, card) = list_of_key(&row.list);

    if let Some(card) = card {
        return physics_card_row_request(content, engine, (card, list), row.index);
    }

    let project = engine.project();
    let part = project.active_part()?;
    let found = project.parts().by_id(part)?;
    let object = format!("objects[\"{}\"]", found.name.replace('\\', "\\\\").replace('"', "\\\""));

    if let Some(modifier) = modifier_index_of_key(&row.list, CACHE_LAYERS_KEY) {
        let root = content.panel_root_of(&modifier_widget_key(modifier, CACHE_FILE_KEY))?;

        return Some(ListRowRequest::Property {
            path: format!("{root}.active_index"),
            index: i64::try_from(row.index).ok()?,
        });
    }

    let built = match list {
        MATERIAL_SLOTS => {
            Action::ObjectData(ObjectDataAction::SetActiveMaterialSlot { part: Some(part.0), slot: row.index })
        }
        VERTEX_GROUPS => {
            Action::ObjectData(ObjectDataAction::SetActiveVertexGroup { part: Some(part.0), group: row.index })
        }
        UV_LAYERS => {
            Action::MeshData(MeshDataAction::SetUvMap { part: Some(part.0), name: name.to_owned(), render: false })
        }
        COLOR_ATTRIBUTES => Action::MeshData(MeshDataAction::SetColorAttribute {
            part: Some(part.0),
            name: name.to_owned(),
            render: false,
        }),
        ATTRIBUTES => {
            Action::MeshData(MeshDataAction::SetActiveAttribute { part: Some(part.0), name: name.to_owned() })
        }
        SHAPE_KEYS => Action::ObjectData(ObjectDataAction::EditShapeKeys {
            owner: ShapeKeyOwner::Mesh(found.mesh?),
            operation: ShapeKeyOperation::SetActive { index: row.index },
        }),
        TEXTURE_PAINT_SLOTS => Action::Paint(PaintAction::SetActivePaintSlot { index: row.index }),
        PARTICLE_SYSTEMS => {
            Action::Particle(ParticleAction::ParticleSystemSetActive { part: Some(part), system: row.index })
        }
        SELECTION_SETS => {
            return Some(ListRowRequest::Property {
                path: format!("{object}.active_selection_set"),
                index: i64::try_from(row.index).ok()?,
            });
        }
        _ => return None,
    };

    Some(ListRowRequest::Action(Box::new(built)))
}
