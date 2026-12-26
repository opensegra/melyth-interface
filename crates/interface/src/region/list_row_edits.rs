use melyth_action_values::rigging::mesh_marker_operations::{ShapeKeyOperation, ShapeKeySettings};
use melyth_actions::actions_rigging::rigging_actions::RiggingAction;
use melyth_actions::grease_pencil_data_action::{GreasePencilDataAction, LayerDropPlace};
use melyth_actions::mesh::mesh_data_actions::mesh_data_action::MeshDataAction;
use melyth_actions::object::object_data_actions::object_data_action::ObjectDataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::part_lists::BoneCollectionTree;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::hit_path::list_row_drop::ListRowDrop;
use crate::panels::bone_collection_rows::{BONE_COLLECTIONS, bone_collection_root};
use crate::panels::list_row_names::named_row;
use crate::panels::properties_content::ListRowOperator;
use crate::panels::stroke_layer_rows::{LAYER_TREE_LIST, tree_node_root};
use crate::region::gltf_variant_rows::gltf_variant_rename;
use crate::region::keying_set_rows::keying_set_rename;
use crate::region::live_property_reading::live_property_of;
use crate::region::melyth_region_lists::{
    ATTRIBUTES, COLOR_ATTRIBUTES, MATERIAL_SLOTS, PARTICLE_SYSTEMS, SELECTION_SETS, SHAPE_KEYS, UV_LAYERS,
    VERTEX_GROUPS,
};
use crate::region::path_key_quoting::quoted;
use crate::region::property_press::property_action_of;
use crate::region::scene_list_rows::scene_list_rename;
use crate::region::stroke_layer_reading::active_stroke_layers;

fn attribute_name(engine: &dyn SnapshotReads, row: &ListRowOperator) -> Option<String> {
    let found = engine.part_lists(engine.active_part()?);
    let names = match (found.mesh_layers, found.stroke_layers) {
        (Some(layers), _) => match row.list.as_str() {
            UV_LAYERS => layers.uv_maps.names,
            COLOR_ATTRIBUTES => layers.color_attributes.names,
            _ => layers.attributes.names,
        },
        (None, Some(lists)) => lists.attributes.names,
        (None, None) => return None,
    };

    names.into_iter().nth(row.index)
}

fn active_bone_collections(engine: &dyn SnapshotReads) -> Option<BoneCollectionTree> {
    engine.part_lists(engine.active_part()?).bone_collections
}

fn name_path(engine: &dyn SnapshotReads, row: &ListRowOperator) -> Option<String> {
    if row.list == LAYER_TREE_LIST {
        let lists = active_stroke_layers(engine)?;

        return Some(format!("{}.name", tree_node_root(&lists.data_name, lists.tree.get(row.index)?)));
    }

    if row.list == BONE_COLLECTIONS {
        let tree = active_bone_collections(engine)?;
        let found = tree.rows.get(row.index).filter(|found| found.is_editable)?;

        return Some(format!("{}.name", bone_collection_root(&tree.armature_name, &found.name)));
    }

    let part = engine.active_part()?;
    let object = format!("objects[\"{}\"]", quoted(&engine.object_facts(part)?.name));

    match row.list.as_str() {
        SELECTION_SETS => {
            let sets = engine.part_lists(part).selection_sets?;

            Some(format!("{object}.selection_sets[\"{}\"].name", quoted(sets.names.get(row.index)?)))
        }
        PARTICLE_SYSTEMS => Some(format!("{object}.particle_systems[{}].name", row.index)),
        MATERIAL_SLOTS => {
            let slot = format!("{object}.material_slots[{}].material", row.index);
            let ShownValue::Text(material) = live_property_of(engine, &slot).value else { return None };

            (!material.is_empty()).then(|| format!("materials[\"{}\"].name", quoted(&material)))
        }
        _ => None,
    }
}

pub fn list_row_rename(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    let row = named_row(path)?;
    let ShownValue::Text(name) = shown else { return None };

    let renamed = scene_list_rename(&row.list, row.index, name)
        .or_else(|| gltf_variant_rename(engine, &row.list, row.index, name));

    if let Some(renamed) = renamed.or_else(|| keying_set_rename(engine, &row.list, row.index, name)) {
        return Some(renamed);
    }

    let part = engine.active_part()?;

    match row.list.as_str() {
        VERTEX_GROUPS => Some(Action::ObjectData(ObjectDataAction::RenameVertexGroup {
            part: Some(part.0),
            group: row.index,
            name: name.clone(),
        })),
        UV_LAYERS | COLOR_ATTRIBUTES | ATTRIBUTES => Some(Action::MeshData(MeshDataAction::RenameAttribute {
            part: Some(part.0),
            name: attribute_name(engine, &row)?,
            new_name: name.clone(),
        })),
        SHAPE_KEYS => {
            let (owner, keys) = engine.part_shape_keys(part)?;
            let settings = ShapeKeySettings { name: name.clone(), ..ShapeKeySettings::of(keys.keys.get(row.index)?) };

            Some(Action::ObjectData(ObjectDataAction::EditShapeKeys {
                owner,
                operation: ShapeKeyOperation::SetKey { index: row.index, settings, gesture: None },
            }))
        }
        _ => property_action_of(engine, &name_path(engine, &row)?, shown, None),
    }
}

pub fn list_row_drop_action(engine: &dyn SnapshotReads, dropped: &ListRowDrop) -> Option<Action> {
    match dropped.list.as_str() {
        LAYER_TREE_LIST => {
            let tree = active_stroke_layers(engine)?.tree;

            Some(Action::GreasePencilData(GreasePencilDataAction::LayerDrop {
                name: tree.get(dropped.from)?.name.clone(),
                target: tree.get(dropped.onto)?.name.clone(),
                place: dropped.place,
            }))
        }
        BONE_COLLECTIONS => {
            let rows = active_bone_collections(engine)?.rows;

            Some(Action::Rigging(RiggingAction::DropBoneCollection {
                name: rows.get(dropped.from)?.name.clone(),
                target: rows.get(dropped.onto)?.name.clone(),
                place: dropped.place,
            }))
        }
        SHAPE_KEYS => Some(Action::ObjectData(ObjectDataAction::EditShapeKeys {
            owner: engine.part_shape_keys(engine.active_part()?)?.0,
            operation: ShapeKeyOperation::MoveSelected {
                onto: dropped.onto,
                below: dropped.place == LayerDropPlace::Below,
            },
        })),
        _ => None,
    }
}
