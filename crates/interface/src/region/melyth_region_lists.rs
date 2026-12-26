use crate::panels::bone_collection_rows::{BONE_COLLECTIONS, armature_root};
use crate::panels::list_site::list_of_key;
use crate::panels::modifier_widget_keys::{CACHE_FILE_KEY, CACHE_LAYERS_KEY, stack_place_of_key, stack_widget_key};
use crate::panels::properties_content::ListContent;
use crate::panels::properties_content::{ListRowOperator, PropertiesContent};
use crate::region::annotation_rows::{ANNOTATION_LAYERS, AnnotationSubject, annotation_layer_request};
use crate::region::collection_exporter_rows::{EXPORTERS, exporter_row_action};
use crate::region::gltf_variant_rows::{gltf_variant_lists_of, gltf_variant_row_request};
use crate::region::keying_set_rows::{keying_set_lists_of, keying_set_row_request};
use crate::region::light_link_reading::light_link_lists_of;
use crate::region::melyth_region_list_rows::ListRowRequest;
use crate::region::melyth_region_physics_lists::{
    POINT_CACHES, edited_point_cache_list, edited_point_cache_request, physics_card_row_request,
};
use crate::region::scene_list_rows::{scene_list_row_request, scene_lists_of};
use crate::region::strip_tab_content::{STRIP_CAMERAS, camera_cut_action};
use crate::region::stroke_layer_reading::{stroke_layer_list_rows, stroke_list_row_action};
use crate::region::workspace_rows::tagged_owners;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::mesh_marker_operations::ShapeKeyOperation;
use melyth_actions::actions_paint::paint_action::PaintAction;
use melyth_actions::actions_physics::particle_action::ParticleAction;
use melyth_actions::mesh::mesh_data_actions::mesh_data_action::MeshDataAction;
use melyth_actions::object::object_data_actions::object_data_action::ObjectDataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::part_lists::{BoneCollectionTree, NamedRows};
use melyth_engine_session::physics_facts::PartPhysicsFacts;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

pub const VERTEX_GROUPS: &str = "vertex_groups";

pub const UV_LAYERS: &str = "uv_layers";

pub const COLOR_ATTRIBUTES: &str = "color_attributes";

pub const ATTRIBUTES: &str = "attributes";

pub const SHAPE_KEYS: &str = "shape_keys";

pub const SELECTION_SETS: &str = "selection_sets";

pub const PARTICLE_SYSTEMS: &str = "particle_systems";

pub const MATERIAL_SLOTS: &str = "material_slots";

pub const ADD_ONS: &str = "addons";

pub const TEXTURE_PAINT_SLOTS: &str = "texture_paint_slots";

pub const GRIDS: &str = "grids";

pub fn listed(rows: Vec<String>, active: Option<usize>) -> ListContent {
    let active = active.filter(|index| *index < rows.len());

    ListContent { rows, active, arrival: None, checks: Vec::new(), icons: Vec::new() }
}

fn listed_rows(rows: NamedRows) -> ListContent {
    listed(rows.names, rows.active)
}

fn bone_collection_list(tree: &BoneCollectionTree) -> (String, ListContent) {
    let names = tree.rows.iter().map(|row| row.name.clone()).collect();

    (BONE_COLLECTIONS.to_owned(), listed(names, tree.active_row))
}

pub fn engine_lists_of(
    engine: &dyn SnapshotReads,
    part: Option<PartId>,
    mode: ViewportMode,
    physics: Option<&PartPhysicsFacts>,
) -> Vec<(String, ListContent)> {
    let mut lists = vec![(ADD_ONS.to_owned(), tagged_owners(engine.workspace_pins()))];

    lists.extend(engine.scene_facts().iter().flat_map(scene_lists_of));
    lists.extend(
        engine
            .scene_facts()
            .iter()
            .flat_map(gltf_variant_lists_of)
            .map(|(list, rows)| (list.to_owned(), listed_rows(rows))),
    );
    lists.extend(engine.scene_timing().into_iter().flat_map(keying_set_lists_of));

    let Some(part_id) = part else { return lists };

    if let Some(systems) = physics.map(|part| &part.particle_systems) {
        lists.push((PARTICLE_SYSTEMS.to_owned(), listed(systems.rows.clone(), Some(systems.active))));
    }

    lists.extend(physics.and_then(|part| edited_point_cache_list(engine, part)));

    if mode == ViewportMode::TexturePaint {
        lists.push((TEXTURE_PAINT_SLOTS.to_owned(), listed_rows(engine.paint_slot_rows(part_id))));
    }

    let found = engine.part_lists(part_id);

    lists.extend(found.volume_grids.map(|rows| (GRIDS.to_owned(), listed_rows(rows))));

    lists.extend(found.vertex_groups.map(|rows| (VERTEX_GROUPS.to_owned(), listed_rows(rows))));

    if let Some(layers) = found.mesh_layers {
        lists.extend([
            (ATTRIBUTES.to_owned(), listed_rows(layers.attributes)),
            (COLOR_ATTRIBUTES.to_owned(), listed_rows(layers.color_attributes)),
            (UV_LAYERS.to_owned(), listed_rows(layers.uv_maps)),
        ]);
    }

    lists.extend(found.stroke_layers.iter().flat_map(stroke_layer_list_rows));
    lists.extend(found.bone_collections.iter().map(bone_collection_list));
    lists.extend(light_link_lists_of(&found));

    lists.extend(engine.part_shape_keys(part_id).map(|(_, keys)| {
        let names = keys.keys.iter().map(|key| key.name.clone()).collect();

        (SHAPE_KEYS.to_owned(), listed(names, Some(keys.active)))
    }));
    lists.extend(found.selection_sets.map(|rows| (SELECTION_SETS.to_owned(), listed_rows(rows))));

    lists
}

pub fn list_row_request(
    content: &PropertiesContent,
    engine: &dyn SnapshotReads,
    row: &ListRowOperator,
) -> Option<ListRowRequest> {
    let name = content.list(&row.list)?.rows.get(row.index)?.clone();
    let (list, card) = list_of_key(&row.list);

    if let Some(card) = card {
        return physics_card_row_request(content, engine, (card, list), row.index);
    }

    if list == POINT_CACHES {
        return edited_point_cache_request(engine, row.index);
    }

    if list == ANNOTATION_LAYERS {
        return annotation_layer_request(engine, AnnotationSubject::Scene, row.index)
            .map(|built| ListRowRequest::Action(Box::new(built)));
    }

    if list == EXPORTERS {
        return Some(ListRowRequest::Action(Box::new(exporter_row_action(engine, row.index))));
    }

    if list == STRIP_CAMERAS {
        return camera_cut_action(row.index).map(|built| ListRowRequest::Action(Box::new(built)));
    }

    let scene_row =
        scene_list_row_request(engine, list, row.index).or_else(|| gltf_variant_row_request(list, row.index));

    if let Some(built) = scene_row.or_else(|| keying_set_row_request(engine, list, row.index)) {
        return Some(ListRowRequest::Action(Box::new(built)));
    }

    if list == BONE_COLLECTIONS {
        let armature = armature_root(&content.bone_collections.as_ref()?.armature_name);

        return Some(ListRowRequest::Text { path: format!("{armature}.collections.active_name"), text: name });
    }

    if let Some(built) = stroke_list_row_action(engine, list, (row.index, &name)) {
        return Some(ListRowRequest::Action(Box::new(built)));
    }

    let part = engine.active_part()?;
    let found = engine.object_facts(part)?;
    let object = format!("objects[\"{}\"]", found.name.replace('\\', "\\\\").replace('"', "\\\""));

    if let Some((stack, place)) = stack_place_of_key(&row.list, CACHE_LAYERS_KEY) {
        let root = content.panel_root_of(&stack_widget_key(stack, place, CACHE_FILE_KEY))?;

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
            owner: engine.part_shape_keys(part)?.0,
            operation: ShapeKeyOperation::Select { index: row.index, extend: false, range: false },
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
