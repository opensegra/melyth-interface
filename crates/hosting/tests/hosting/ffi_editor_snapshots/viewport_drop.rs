use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::object::ObjectAction;
use melyth_operators::session_asset_core::viewport_drop_answer::{DroppedOnViewport, viewport_drop, viewport_drop_tip};
use melyth_actions::operator_ids::Action;
use melyth_operators::session_asset_core::viewport_asset_drop::{
    ViewportDragKind, ViewportDragSubject, ViewportDropPlace,
};

fn dropped(block_kind: DataBlockKind, drag_kind: ViewportDragKind, place: ViewportDropPlace) -> DroppedOnViewport {
    DroppedOnViewport {
        subject: ViewportDragSubject {
            drag_kind,
            block_kind,
            name: "Skin".to_owned(),
            imports_linked: false,
            dimensions_metres: None,
            node_tree_is_geometry: block_kind == DataBlockKind::NodeTree,
        },
        place,
        data_block: Some(42),
        library_path: None,
        x: 512,
        y: 384,
        width: 1024,
        height: 768,
    }
}

fn over_the_character() -> ViewportDropPlace {
    ViewportDropPlace {
        object_under_cursor: Some("Character".to_owned()),
        object_under_cursor_is_editable: true,
        material_slot_under_cursor: Some(2),
        ..ViewportDropPlace::default()
    }
}

#[test]
fn a_material_dropped_on_a_character_runs_drop_named_material_at_the_pointer() {
    let drop = dropped(DataBlockKind::Material, ViewportDragKind::ExternalAsset, over_the_character());
    let answered = viewport_drop(&drop).unwrap_or_else(|| panic!("the material drop box"));

    assert_eq!(answered.drop_box.operator, OperatorId::OBJECT_DROP_NAMED_MATERIAL.idname());
    assert_eq!(
        answered.action,
        Action::Object(ObjectAction::DropNamedMaterial {
            material: 42,
            x: 512,
            y: 384,
            width: Some(1024),
            height: Some(768)
        })
    );
    assert_eq!(
        viewport_drop_tip(&drop).as_deref(),
        Some("Drop Skin on Character (slot 2)"),
        "the tip is drop_named_material_tooltip's"
    );
}

#[test]
fn an_object_drag_runs_add_named_and_an_object_asset_runs_transform_to_mouse() {
    let local = dropped(DataBlockKind::Object, ViewportDragKind::LocalDataBlock, ViewportDropPlace::default());
    let asset = dropped(DataBlockKind::Object, ViewportDragKind::ExternalAsset, ViewportDropPlace::default());

    assert_eq!(
        viewport_drop(&local).map(|answered| answered.action),
        Some(Action::Interface(InterfaceAction::AddNamed {
            object: 42,
            x: 512,
            y: 384,
            width: Some(1024),
            height: Some(768)
        }))
    );
    assert!(
        matches!(
            viewport_drop(&asset).map(|answered| answered.action),
            Some(Action::Object(ObjectAction::TransformToMouse { .. }))
        ),
        "an external asset is placed by transform_to_mouse"
    );
}

#[test]
fn a_geometry_node_group_from_this_file_shows_the_group_selector_and_an_asset_does_not() {
    let local = dropped(DataBlockKind::NodeTree, ViewportDragKind::LocalDataBlock, over_the_character());
    let asset = dropped(DataBlockKind::NodeTree, ViewportDragKind::ExternalAsset, over_the_character());
    let selector_of = |drop: &DroppedOnViewport| match viewport_drop(drop).map(|answered| answered.action) {
        Some(Action::Object(ObjectAction::DropGeometryNodes { show_node_group_selector, .. })) => {
            Some(show_node_group_selector)
        }
        _ => None,
    };

    assert_eq!(selector_of(&local), Some(true));
    assert_eq!(selector_of(&asset), Some(false));
}

#[test]
fn an_object_data_drag_runs_data_instance_add_and_a_world_runs_drop_world() {
    let mesh = dropped(DataBlockKind::Mesh, ViewportDragKind::LocalDataBlock, ViewportDropPlace::default());
    let world = dropped(DataBlockKind::World, ViewportDragKind::LocalDataBlock, ViewportDropPlace::default());

    assert!(matches!(
        viewport_drop(&mesh).map(|answered| answered.action),
        Some(Action::Object(ObjectAction::AddDataInstance { data_block: 42, .. }))
    ));
    assert_eq!(
        viewport_drop(&world).map(|answered| answered.action),
        Some(Action::Object(ObjectAction::DropWorld { world: 42 }))
    );
}

#[test]
fn a_drag_over_a_region_overlap_has_no_drop_and_no_tip() {
    let covered = DroppedOnViewport {
        place: ViewportDropPlace { over_region_overlap: true, ..ViewportDropPlace::default() },
        ..dropped(DataBlockKind::Object, ViewportDragKind::LocalDataBlock, ViewportDropPlace::default())
    };

    assert!(viewport_drop(&covered).is_none());
    assert!(viewport_drop_tip(&covered).is_none());
}
