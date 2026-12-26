use crate::ffi_host::melyth_engine::{HostedEngine, MelythEngine};
use crate::ffi_screen::melyth_screen_drop::dropped_on_property;
use crate::part_hosts::node_editor_host::drop_on_node_area;
use melyth_action_values::asset_catalog::data_block::AssetIdType;
use melyth_action_values::asset_catalog::metadata::AssetImportMethod;
use melyth_action_values::document::material_id::MaterialId;
use melyth_actions::actions_library::library_action::LibraryAction;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::object::{ObjectAction, ObjectAddAction};
use melyth_actions::operator_ids::Action;
use melyth_interface::hit_path::drag_payload::{DraggedAsset, DraggedAssetSource, library_file_of};
use melyth_interface::operations::new_node::NewNode;
use melyth_interface::operations::node_editor_operator::{DroppedDataBlock, NodeEditorOperator};
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::melyth_screen_drop::{MATERIAL_SLOT_LEAF, MATERIAL_SLOTS_ROOT};
use melyth_interface::view_state::screen_entry::ScreenEntry;
use melyth_interface_draw::point_rect::RegionPoint;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DroppedPixel {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub view: Option<u32>,
}

fn imported_as(path: &str, method: AssetImportMethod) -> LibraryAction {
    let links = matches!(method, AssetImportMethod::Link | AssetImportMethod::Pack);

    match links {
        true => LibraryAction::Link {
            filepath: Some(path.to_owned()),
            directory: None,
            filename: None,
            files: None,
            relative_path: None,
            autoselect: Some(true),
            active_collection: Some(true),
            instance_collections: Some(false),
            instance_object_data: Some(false),
            pack: Some(method == AssetImportMethod::Pack),
        },
        false => LibraryAction::Append {
            filepath: Some(path.to_owned()),
            directory: None,
            filename: None,
            files: None,
            relative_path: None,
            autoselect: Some(true),
            active_collection: Some(true),
            instance_collections: Some(false),
            instance_object_data: Some(false),
            set_fake: None,
            use_recursive: None,
            do_reuse_local_id: Some(method == AssetImportMethod::AppendReuse),
            clear_asset_data: Some(true),
        },
    }
}

fn whole_drop_action(asset: &DraggedAsset, pixel: DroppedPixel) -> Option<Action> {
    let DraggedAssetSource::Library { path, import_method, uses_instance } = &asset.source else { return None };
    let filepath = library_file_of(path, &asset.name)?;

    match asset.id_type {
        AssetIdType::Collection => Some(Action::Library(LibraryAction::CollectionExternalAssetDrop {
            filepath,
            collection: asset.name.clone(),
            import_method: Some(*import_method),
            use_instance: Some(*uses_instance),
            align: None,
            location: None,
            rotation: None,
            drop_x: Some(pixel.x),
            drop_y: Some(pixel.y),
            width: Some(pixel.width),
            height: Some(pixel.height),
            view: pixel.view,
        })),
        AssetIdType::Scene => Some(Action::Library(LibraryAction::DropSceneAsset {
            filepath,
            scene: asset.name.clone(),
            import_method: Some(*import_method),
        })),
        _ => None,
    }
}

fn placed_object(object: u64, is_local: bool, pixel: DroppedPixel) -> Action {
    let DroppedPixel { x, y, width, height, view } = pixel;
    let (x, y, width, height) = (Some(x), Some(y), Some(width), Some(height));

    match is_local {
        true => Action::Interface(InterfaceAction::AddNamed {
            object,
            x,
            y,
            width,
            height,
            view,
            linked: false,
            matrix: None,
        }),
        false => Action::Object(ObjectAction::TransformToMouse {
            object: Some(object),
            x,
            y,
            width,
            height,
            view,
            matrix: None,
        }),
    }
}

fn placing_action(id_type: AssetIdType, data_block: u64, is_local: bool, pixel: DroppedPixel) -> Option<Action> {
    let DroppedPixel { x, y, width, height, view } = pixel;

    match id_type {
        AssetIdType::Object => Some(placed_object(data_block, is_local, pixel)),
        AssetIdType::Collection => Some(Action::ObjectAdd(ObjectAddAction::AddCollectionInstance {
            collection: data_block,
            align: None,
            location_metres: None,
            reference_euler_radians: None,
            scale: None,
            drop_x: Some(x),
            drop_y: Some(y),
            width: Some(width),
            height: Some(height),
            view,
        })),
        AssetIdType::Material => Some(Action::Object(ObjectAction::DropNamedMaterial {
            material: data_block,
            x,
            y,
            width: Some(width),
            height: Some(height),
            view,
        })),
        AssetIdType::NodeTree => Some(Action::Object(ObjectAction::DropGeometryNodes {
            node_tree: data_block,
            x,
            y,
            width: Some(width),
            height: Some(height),
            view,
            show_node_group_selector: is_local,
        })),
        AssetIdType::World => Some(Action::Object(ObjectAction::DropWorld { world: data_block })),
        AssetIdType::Brush | AssetIdType::Action | AssetIdType::Scene => None,
    }
}

fn node_operator(id_type: AssetIdType, data_block: u64, location: [f32; 2]) -> Option<NodeEditorOperator> {
    let block = match id_type {
        AssetIdType::NodeTree => {
            let node = NewNode::Group { group: data_block };

            return Some(NodeEditorOperator::AddNew { node, location: Some(location) });
        }
        AssetIdType::Object => DroppedDataBlock::Object(data_block),
        AssetIdType::Collection => DroppedDataBlock::Collection(data_block),
        AssetIdType::Material => DroppedDataBlock::Material(data_block),
        _ => return None,
    };

    Some(NodeEditorOperator::AddDataBlock { block, location })
}

fn data_block_of(engine: &mut HostedEngine, asset: &DraggedAsset) -> Option<u64> {
    match &asset.source {
        DraggedAssetSource::ThisProject { data_block } => Some(*data_block),
        DraggedAssetSource::Library { path, import_method, .. } => {
            let imported = engine.apply_action(Action::Library(imported_as(path, *import_method))).ok()?;

            imported.created().first().copied()
        }
    }
}

fn dropped_in_view(melyth: &mut MelythEngine, asset: &DraggedAsset, pixel: DroppedPixel) -> bool {
    if let Some(action) = whole_drop_action(asset, pixel) {
        return melyth.engine.apply_action(action).is_ok();
    }

    let is_local = matches!(asset.source, DraggedAssetSource::ThisProject { .. });

    if placing_action(asset.id_type, 0, is_local, pixel).is_none() {
        return false;
    }

    melyth.engine.begin_one_undo_step();

    let placed = data_block_of(&mut melyth.engine, asset)
        .and_then(|data_block| placing_action(asset.id_type, data_block, is_local, pixel))
        .is_some_and(|action| melyth.engine.apply_action(action).is_ok());

    melyth.engine.end_one_undo_step();

    placed || !is_local
}

fn dropped_in_nodes(
    melyth: &mut MelythEngine,
    entry: &mut ScreenEntry,
    point: RegionPoint,
    asset: &DraggedAsset,
) -> bool {
    if node_operator(asset.id_type, 0, [0.0, 0.0]).is_none() {
        return false;
    }

    melyth.engine.begin_one_undo_step();

    let data_block = data_block_of(&mut melyth.engine, asset);
    let added = data_block.is_some_and(|data_block| {
        drop_on_node_area(melyth, entry, point, |location| node_operator(asset.id_type, data_block, location))
    });

    melyth.engine.end_one_undo_step();

    let imported = data_block.is_some() && matches!(asset.source, DraggedAssetSource::Library { .. });

    added || imported
}

pub fn dropped_asset_on_property(melyth: &mut MelythEngine, path: &str, asset: &DraggedAsset) -> bool {
    let on_a_material_slot = path.contains(MATERIAL_SLOTS_ROOT) && path.ends_with(MATERIAL_SLOT_LEAF);

    match &asset.source {
        DraggedAssetSource::ThisProject { .. } => dropped_on_property(melyth, path, &asset.name),
        DraggedAssetSource::Library { .. } if on_a_material_slot && asset.id_type == AssetIdType::Material => {
            melyth.engine.begin_one_undo_step();

            let imported = data_block_of(&mut melyth.engine, asset);
            let name = imported.and_then(|material| {
                melyth.engine.published_snapshot().material(MaterialId(material)).map(|found| found.name.clone())
            });

            if let Some(name) = name {
                dropped_on_property(melyth, path, &name);
            }

            melyth.engine.end_one_undo_step();

            imported.is_some()
        }
        DraggedAssetSource::Library { .. } => false,
    }
}

pub fn dropped_asset_in_area(
    melyth: &mut MelythEngine,
    entry: &mut ScreenEntry,
    point: RegionPoint,
    pixels_per_point: f32,
    asset: &DraggedAsset,
) -> bool {
    let Some(area) = entry.screen.shown_screen().and_then(|screen| screen.area_at(point)) else { return false };

    if area.region().family() != AreaFamily::Viewport {
        return dropped_in_nodes(melyth, entry, point, asset);
    }

    let pixel = DroppedPixel {
        x: ((point.x - area.content.x) * pixels_per_point).max(0.0) as u32,
        y: ((point.y - area.content.y) * pixels_per_point).max(0.0) as u32,
        width: (area.content.width * pixels_per_point) as u32,
        height: (area.content.height * pixels_per_point) as u32,
        view: area.bound_view,
    };

    dropped_in_view(melyth, asset, pixel)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PIXEL: DroppedPixel = DroppedPixel { x: 40, y: 30, width: 800, height: 600, view: Some(2) };

    fn library_asset(id_type: AssetIdType, import_method: AssetImportMethod) -> DraggedAsset {
        DraggedAsset {
            name: "Chair".to_owned(),
            id_type,
            source: DraggedAssetSource::Library {
                path: format!("/lib/props.melyth/{}/Chair", id_type.library_group()),
                import_method,
                uses_instance: true,
            },
        }
    }

    #[test]
    fn a_library_collection_drops_as_one_operation_under_the_pointer() {
        let asset = library_asset(AssetIdType::Collection, AssetImportMethod::Append);
        let action = whole_drop_action(&asset, PIXEL);

        assert!(matches!(
            action,
            Some(Action::Library(LibraryAction::CollectionExternalAssetDrop {
                filepath,
                collection,
                use_instance: Some(true),
                drop_x: Some(40),
                drop_y: Some(30),
                view: Some(2),
                ..
            })) if filepath == "/lib/props.melyth" && collection == "Chair"
        ));
    }

    #[test]
    fn a_local_object_is_added_again_and_an_imported_one_is_moved_to_the_pointer() {
        let local = placing_action(AssetIdType::Object, 7, true, PIXEL);
        let imported = placing_action(AssetIdType::Object, 7, false, PIXEL);

        assert!(matches!(local, Some(Action::Interface(InterfaceAction::AddNamed { object: 7, .. }))));
        assert!(matches!(
            imported,
            Some(Action::Object(ObjectAction::TransformToMouse { object: Some(7), x: Some(40), .. }))
        ));
    }

    #[test]
    fn packing_links_and_reusing_appends() {
        let packed = imported_as("/lib/props.melyth/Object/Chair", AssetImportMethod::Pack);
        let reused = imported_as("/lib/props.melyth/Object/Chair", AssetImportMethod::AppendReuse);

        assert!(matches!(packed, LibraryAction::Link { pack: Some(true), .. }));
        assert!(matches!(
            reused,
            LibraryAction::Append { do_reuse_local_id: Some(true), clear_asset_data: Some(true), .. }
        ));
    }

    #[test]
    fn a_brush_has_nowhere_to_drop() {
        assert!(placing_action(AssetIdType::Brush, 7, true, PIXEL).is_none());
        assert!(node_operator(AssetIdType::Brush, 7, [0.0, 0.0]).is_none());
    }
}
